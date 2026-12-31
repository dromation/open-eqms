//! Statistical process control: control charts of the numeric values recorded on a
//! characteristic, and its process capability against the limits its requirement states.
//! The values are read through the Query Engine (the measurement source, ordered by the
//! time they were recorded); the arithmetic is `spc_model`. Nothing is stored for a chart.

use super::super::*;
use super::{by_id, field, rows};
use crate::measurement_query_adapter::{
    measurements_from_history, recorded_values, MeasurementQuerySource, MEASUREMENT_RECORD_TYPE,
    MEASUREMENT_SOURCE,
};
use crate::spc_model::{
    attribute_chart, capability, control_chart, figure, parse_requirement, ppk_trend, preliminary,
    reading, signals, signals_each, ChartKind, ControlChart, PpkTrend, Signal, CAPABLE_PPK,
    LEAST_MEAN_COUNT, PPK_WINDOW,
};
use crate::view_model::{
    Cell, Chart, ChartLine, Finding, Kpi, Page, PageAction, Table, TableRow, Tone,
};

/// How the values are charted: one by one, or as means and ranges of subgroups.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpcView {
    Individuals,
    XbarR(usize),
    XbarS(usize),
    /// Each batch or part measured is a subgroup of its own.
    ByBatch,
    Count,
    Share,
    Defective,
    Rate,
}

impl SpcView {
    const ALL: [SpcView; 11] = [
        SpcView::Individuals,
        SpcView::XbarR(3),
        SpcView::XbarR(4),
        SpcView::XbarR(5),
        SpcView::XbarS(8),
        SpcView::XbarS(10),
        SpcView::ByBatch,
        SpcView::Count,
        SpcView::Share,
        SpcView::Defective,
        SpcView::Rate,
    ];

    fn title(self) -> String {
        match self {
            SpcView::Individuals => "Individual values (I-MR)".to_owned(),
            SpcView::XbarR(size) => format!("Subgroups of {size} (Xbar-R)"),
            SpcView::XbarS(size) => format!("Subgroups of {size} (Xbar-S)"),
            SpcView::ByBatch => "Subgroups by batch".to_owned(),
            SpcView::Count => "Counts of defects (c chart)".to_owned(),
            SpcView::Share => "Share defective (p chart)".to_owned(),
            SpcView::Defective => "Defectives (np chart)".to_owned(),
            SpcView::Rate => "Defects per unit (u chart)".to_owned(),
        }
    }

    pub fn page_id(self) -> String {
        match self {
            SpcView::Individuals => "spc".to_owned(),
            SpcView::XbarR(size) => format!("spc-xbar{size}"),
            SpcView::XbarS(size) => format!("spc-xbars{size}"),
            SpcView::ByBatch => "spc-batch".to_owned(),
            SpcView::Count => "spc-count".to_owned(),
            SpcView::Share => "spc-p".to_owned(),
            SpcView::Defective => "spc-np".to_owned(),
            SpcView::Rate => "spc-u".to_owned(),
        }
    }

    pub fn of(page: &str) -> Option<SpcView> {
        Self::ALL.into_iter().find(|view| view.page_id() == page)
    }

    fn kind(self) -> ChartKind {
        match self {
            SpcView::Individuals => ChartKind::Individuals,
            SpcView::XbarR(size) => ChartKind::XbarR(size),
            SpcView::XbarS(size) => ChartKind::XbarS(size),
            // The size is that of the batches: `by_batch`.
            SpcView::ByBatch => ChartKind::Individuals,
            SpcView::Count => ChartKind::Count,
            SpcView::Share => ChartKind::Share,
            SpcView::Defective => ChartKind::Defective,
            SpcView::Rate => ChartKind::Rate,
        }
    }
}

/// The values of each assignment in order, each with its sample size when it was a count and
/// the batch or part it was measured on.
type SizedValues = BTreeMap<String, Vec<(f64, Option<u32>, String)>>;

/// What one characteristic of one element says, with its chart when there are enough values.
struct Series {
    assignment: String,
    characteristic: String,
    place: String,
    requirement: String,
    values: Vec<f64>,
    /// The sample size of each value, when it was a count and its size was given.
    sizes: Vec<Option<u32>>,
    /// The batch or part of each value; empty when none was said.
    batches: Vec<String>,
}

/// The subgroups of the batches: the values measured one after another on the same batch or
/// part. Only groups of the usual size are charted, and what is left out is said.
struct Batches {
    size: usize,
    names: Vec<String>,
    values: Vec<f64>,
    left_out: Vec<String>,
}

fn by_batch(item: &Series) -> Result<Batches, String> {
    let mut groups: Vec<(String, Vec<f64>)> = Vec::new();
    let mut unnamed = 0;
    for (value, batch) in item.values.iter().zip(&item.batches) {
        if batch.is_empty() {
            unnamed += 1;
            continue;
        }
        match groups.last_mut().filter(|group| group.0 == *batch) {
            Some(group) => group.1.push(*value),
            None => groups.push((batch.clone(), vec![*value])),
        }
    }
    // The size most groups have; of two as common, the larger.
    let mut sizes = BTreeMap::<usize, usize>::new();
    for group in groups.iter().filter(|group| group.1.len() > 1) {
        *sizes.entry(group.1.len()).or_default() += 1;
    }
    let size = sizes
        .iter()
        .max_by_key(|(size, count)| (**count, **size))
        .map(|(size, _)| *size)
        .filter(|size| *size <= 25)
        .ok_or("subgroups by batch need values with a batch or part, 2 to 25 on each")?;
    let (kept, other): (Vec<_>, Vec<_>) = groups.into_iter().partition(|g| g.1.len() == size);
    if kept.len() < 2 {
        return Err(format!(
            "subgroups by batch need at least two batches of the same size; {} has {size}",
            kept.len()
        ));
    }
    let mut left_out: Vec<String> = other
        .iter()
        .map(|group| format!("{} has {} values, not {size}", group.0, group.1.len()))
        .collect();
    if unnamed > 0 {
        left_out.push(format!("{unnamed} values have no batch or part"));
    }
    Ok(Batches {
        size,
        names: kept.iter().map(|group| group.0.clone()).collect(),
        values: kept.into_iter().flat_map(|group| group.1).collect(),
        left_out,
    })
}

/// The chart of a series in a view, and what is to be said about it: an attribute chart takes
/// only the values that have a sample size. When the view cannot draw the values, the chart of
/// individual values is shown instead, and why.
fn chart_for(item: &Series, view: SpcView) -> (Option<ControlChart>, Option<String>) {
    let kind = view.kind();
    let individuals = || control_chart(&item.values, ChartKind::Individuals);
    if view == SpcView::ByBatch {
        return match by_batch(item) {
            Ok(batches) => {
                // Ranges up to 10 in a group, standard deviations above.
                let kind = if batches.size <= 10 {
                    ChartKind::XbarR(batches.size)
                } else {
                    ChartKind::XbarS(batches.size)
                };
                (
                    control_chart(&batches.values, kind),
                    (!batches.left_out.is_empty()).then(|| batches.left_out.join("; ")),
                )
            }
            Err(why) => (individuals(), Some(why)),
        };
    }
    if matches!(
        kind,
        ChartKind::Share | ChartKind::Defective | ChartKind::Rate
    ) {
        let (counts, sizes): (Vec<f64>, Vec<u32>) = item
            .values
            .iter()
            .zip(&item.sizes)
            .filter_map(|(value, size)| size.map(|size| (*value, size)))
            .unzip();
        let left = item.values.len() - counts.len();
        return match attribute_chart(&counts, &sizes, kind) {
            Ok(chart) => (
                Some(chart),
                (left > 0).then(|| {
                    format!(
                        "{left} values have no sample size (--of) and are left out of the chart"
                    )
                }),
            ),
            Err(why) => (
                individuals(),
                Some(format!("{why}; give the size with Record value (Out of)")),
            ),
        };
    }
    match control_chart(&item.values, kind) {
        Some(chart) => (Some(chart), None),
        None => (
            individuals(),
            (view == SpcView::Count)
                .then(|| "a c chart needs counts: whole values that are not negative".to_owned()),
        ),
    }
}

/// How many of the latest windows the finding names the start of.
const TREND_SHOWN: usize = 20;

fn tone_of(index: Option<f64>) -> Tone {
    match index {
        Some(index) if index >= 1.33 => Tone::Green,
        Some(index) if index >= 1.0 => Tone::Orange,
        Some(_) => Tone::Red,
        None => Tone::Blue,
    }
}

fn shown(index: Option<f64>) -> String {
    index.map_or_else(|| "-".to_owned(), figure)
}

impl DemoApp {
    /// The numeric values of every assignment, in the order they were recorded, read through
    /// the Query Engine.
    pub(super) fn numeric_values(&self) -> Result<BTreeMap<String, Vec<f64>>, String> {
        Ok(self
            .sized_values()?
            .into_iter()
            .map(|(assignment, values)| {
                (
                    assignment,
                    values.into_iter().map(|(value, _, _)| value).collect(),
                )
            })
            .collect())
    }

    /// The recorded values that match, in the order they were recorded, through the Query
    /// Engine and authorized record by record.
    pub(super) fn query_measurements(&self, predicate: Predicate) -> Result<QueryResult, String> {
        let through = self
            .view_position
            .unwrap_or_else(|| self.history.last_position());
        let measurements = measurements_from_history(&self.history, through);
        let policy = demo_query_security_engine(
            MEASUREMENT_SOURCE,
            MEASUREMENT_RECORD_TYPE,
            measurements
                .iter()
                .map(|measurement| measurement.id.clone()),
        )?;
        let source = MeasurementQuerySource::new(measurements);
        let query = QueryDefinition::new(
            QuerySourceRef::new(MEASUREMENT_SOURCE),
            TemporalScope::Current,
            None,
            PartialResultPolicy::AllowIncomplete,
            PresentationType::RecordSet,
        )
        .with_predicate(predicate)
        .with_sort(vec![SortSpec::new("position", SortDirection::Ascending)]);
        QueryEngine::new()
            .execute_one_shot(
                &source,
                &policy,
                QueryExecutionRequest {
                    query,
                    caller_context: QueryCallerPermissionContext::new(DEMO_CALLER_CONTEXT),
                    result_id: QueryResultId::new("demo-measurements"),
                    pagination: Pagination::unpaginated(),
                },
            )
            .map_err(|error| error.to_string())
    }

    /// As `numeric_values`, each value with the sample size it was counted in, if any.
    fn sized_values(&self) -> Result<SizedValues, String> {
        let result = self.query_measurements(Predicate::Exists {
            field: "numeric".to_owned(),
        })?;
        let mut values = SizedValues::new();
        for item in &result.items {
            if let (
                Some(PropertyValue::Reference(assignment)),
                Some(PropertyValue::Number(number)),
            ) = (item.fields.get("assignment"), item.fields.get("numeric"))
            {
                let of = match item.fields.get("of") {
                    Some(PropertyValue::Number(of)) => Some(*of as u32),
                    _ => None,
                };
                values
                    .entry(assignment.as_str().to_owned())
                    .or_default()
                    .push((
                        *number,
                        of,
                        match item.fields.get("sample") {
                            Some(PropertyValue::Text { value, .. }) => value.trim().to_owned(),
                            _ => String::new(),
                        },
                    ));
            }
        }
        Ok(values)
    }

    pub(super) fn page_spc_view(
        &mut self,
        view: SpcView,
        select: Option<&str>,
    ) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let values = self.sized_values()?;
        let assignments = by_id(rows(&self.query_quality(ASSIGNMENT_TYPE, None, None)?));
        let characteristics = by_id(rows(&self.query_quality(
            CHARACTERISTIC_TYPE,
            None,
            None,
        )?));
        let subjects = by_id(rows(&self.query_quality(SUBJECT_TYPE, None, None)?));
        let series = values
            .into_iter()
            .filter_map(|(id, values)| {
                let assignment = assignments.get(&id)?;
                let characteristic = characteristics.get(&assignment.text("characteristic")?);
                let subject = subjects.get(&assignment.text("subject")?);
                Some(Series {
                    characteristic: field(characteristic, "name"),
                    place: field(subject, "name"),
                    requirement: field(Some(assignment), "requirement"),
                    assignment: id,
                    sizes: values.iter().map(|(_, of, _)| *of).collect(),
                    batches: values.iter().map(|(_, _, batch)| batch.clone()).collect(),
                    values: values.into_iter().map(|(value, _, _)| value).collect(),
                })
            })
            .collect::<Vec<_>>();

        // The selection can be the assignment, or the characteristic or the element of it.
        let chosen = match select {
            None => None,
            Some(id) => Some(
                series
                    .iter()
                    .find(|series| {
                        series.assignment == id
                            || assignments
                                .get(&series.assignment)
                                .is_some_and(|assignment| {
                                    assignment.text("characteristic").as_deref() == Some(id)
                                        || assignment.text("subject").as_deref() == Some(id)
                                })
                    })
                    .ok_or_else(|| format!("{id} has no numeric values recorded to chart"))?,
            ),
        };

        let mut table_rows = Vec::new();
        for item in &series {
            let limits = parse_requirement(&item.requirement);
            let (chart, _) = chart_for(item, view);
            let found = chart
                .as_ref()
                .and_then(|chart| capability(&item.values, chart.sigma_within, limits));
            let index = found.and_then(|found| found.cpk);
            table_rows.push(TableRow {
                id: item.assignment.clone(),
                cells: vec![
                    Cell::Link(item.assignment.clone()),
                    Cell::text(item.characteristic.clone()),
                    Cell::text(item.place.clone()),
                    Cell::text(item.values.len().to_string()),
                    Cell::text(figure(crate::spc_model::mean(&item.values))),
                    Cell::text(item.requirement.clone()),
                    Cell::text(shown(index)),
                    match index {
                        Some(index) => Cell::Pill(reading(index).to_owned(), tone_of(Some(index))),
                        None => Cell::Pill("no limits".to_owned(), Tone::Blue),
                    },
                ],
            });
        }
        let table = Table {
            title: "Characteristics with measured values".to_owned(),
            columns: [
                "ID",
                "Characteristic",
                "Element",
                "Values",
                "Mean",
                "Requirement",
                "Cpk",
                "Reading",
            ]
            .map(str::to_owned)
            .to_vec(),
            rows: table_rows,
        };

        let mut page = Page {
            id: view.page_id(),
            title: match (view, chosen) {
                (SpcView::Individuals, _) | (_, None) => "SPC control charts".to_owned(),
                (view, Some(_)) => format!("SPC control charts: {}", view.title().to_lowercase()),
            },
            description: "Control limits and process capability of the values recorded with \
                          record-value; the limits of the requirement come from its text."
                .to_owned(),
            actions: Vec::new(),
            kpis: Vec::new(),
            charts: Vec::new(),
            tables: vec![table],
            detail: None,
            findings: Vec::new(),
        };
        if series.is_empty() {
            page.findings.push(Finding {
                title: "nothing to chart yet: record numeric values with record-value".to_owned(),
                items: Vec::new(),
            });
        }
        // Without a gauge nothing can be measured: registering one is offered until there is.
        let no_gauge = self
            .measuring_equipment()
            .is_ok_and(|found| found.is_empty());
        let new_gauge = no_gauge.then(|| PageAction {
            label: "New gauge".to_owned(),
            command: "add-equipment --class=measuring_equipment".to_owned(),
        });
        let Some(item) = chosen else {
            page.actions.extend(new_gauge);
            return Ok(page);
        };

        let id = item.assignment.as_str();
        page.actions = SpcView::ALL
            .into_iter()
            .filter(|other| *other != view)
            .map(|other| PageAction {
                label: other.title(),
                command: format!("page {} --select={id}", other.page_id()),
            })
            .collect();
        page.actions.extend(new_gauge);
        page.actions.push(PageAction {
            label: "Measure".to_owned(),
            command: format!("measure {id}"),
        });
        page.actions.push(PageAction {
            label: "Record value".to_owned(),
            command: format!("record-value {id}"),
        });
        page.actions.push(PageAction {
            label: "Wrong value".to_owned(),
            command: format!("mark-value-wrong {id}"),
        });
        page.actions.push(PageAction {
            label: "PDF report".to_owned(),
            command: "report record".to_owned(),
        });
        if !self.measured_samples().is_empty() {
            page.actions.push(PageAction {
                label: "Batch report".to_owned(),
                command: "report batch".to_owned(),
            });
        }
        page.tables.push(self.values_table(id));
        let limits = parse_requirement(&item.requirement);
        let (chart, said) = chart_for(item, view);
        let Some(chart) = chart else {
            page.findings.push(Finding {
                title: format!(
                    "{} {} @ {}: a chart needs at least two values (two subgroups for Xbar-R)",
                    id, item.characteristic, item.place
                ),
                items: Vec::new(),
            });
            return Ok(page);
        };
        // A count is not a measured value: no capability index is read from it.
        let counts = chart.kind.counts();
        let found = capability(&item.values, chart.sigma_within, limits).filter(|_| !counts);
        // An index from few values is shown, and said to be preliminary (PRS-000 44.3).
        let early = preliminary(&chart)
            .filter(|_| counts || found.is_some_and(|found| found.cpk.or(found.ppk).is_some()));
        let kpi = |label: &str, value: String, foot: &str, tone: Tone| Kpi {
            label: label.to_owned(),
            value,
            foot: foot.to_owned(),
            tone,
        };
        page.kpis = vec![
            kpi(
                "Cpk",
                shown(found.and_then(|found| found.cpk)),
                &match found.and_then(|found| found.cpk) {
                    Some(cpk) if early.is_some() => format!("{}, preliminary", reading(cpk)),
                    Some(cpk) => reading(cpk).to_owned(),
                    None if counts => "not read from counts".to_owned(),
                    None => "needs a limit and spread".to_owned(),
                },
                tone_of(found.and_then(|found| found.cpk)),
            ),
            kpi(
                "Cp",
                shown(found.and_then(|found| found.cp)),
                &match (limits.lower, limits.upper) {
                    _ if counts => "not read from counts".to_owned(),
                    (Some(lower), Some(upper)) => {
                        format!("limits {} to {}", figure(lower), figure(upper))
                    }
                    (Some(lower), None) => format!("at least {}", figure(lower)),
                    (None, Some(upper)) => format!("at most {}", figure(upper)),
                    (None, None) => "no limits in the requirement".to_owned(),
                },
                tone_of(found.and_then(|found| found.cp)),
            ),
            kpi(
                "Ppk",
                shown(found.and_then(|found| found.ppk)),
                if counts {
                    "not read from counts"
                } else {
                    "overall spread"
                },
                tone_of(found.and_then(|found| found.ppk)),
            ),
            // A chart of counts has its own centre: a share or a number per unit or sample.
            if counts {
                kpi(
                    "Centre line",
                    figure(chart.centre),
                    "of the chart shown",
                    Tone::Blue,
                )
            } else {
                kpi(
                    "Mean",
                    figure(crate::spc_model::mean(&item.values)),
                    &item.requirement,
                    Tone::Blue,
                )
            },
            kpi(
                "Values",
                item.values.len().to_string(),
                &view_label(&chart),
                Tone::Blue,
            ),
        ];

        let (main, spread, found_signals) = charts_of(&chart);
        page.kpis.push(kpi(
            "Signals",
            found_signals.len().to_string(),
            "points that break a rule",
            if found_signals.is_empty() {
                Tone::Green
            } else {
                Tone::Red
            },
        ));
        page.charts = vec![main, spread];
        // The points of a chart by batch are named by their batch.
        if view == SpcView::ByBatch && chart.kind != ChartKind::Individuals {
            if let Ok(batches) = by_batch(item) {
                for drawn in &mut page.charts {
                    drawn.labels.clone_from(&batches.names);
                }
            }
        }
        if !found_signals.is_empty() {
            page.findings.push(Finding {
                title: "signals: the process may not be stable".to_owned(),
                items: found_signals
                    .iter()
                    .map(|signal| {
                        format!(
                            "point {} ({}): {}",
                            signal.index + 1,
                            figure(chart.points[signal.index]),
                            signal.rule.text()
                        )
                    })
                    .collect(),
            });
        }
        if let Some(said) = said {
            page.findings.push(Finding {
                title: if counts
                    || (view == SpcView::ByBatch && chart.kind != ChartKind::Individuals)
                {
                    "some values are not on the chart"
                } else {
                    "the chart asked for cannot be drawn; individual values are shown"
                }
                .to_owned(),
                items: vec![said],
            });
        }
        if !chart.point_limits.is_empty() {
            page.findings.push(Finding {
                title: "the samples differ in size".to_owned(),
                items: vec![
                    "The lines drawn are the limits for the average size; each point is judged with the limits of its own size."
                        .to_owned(),
                ],
            });
        }
        if counts && chart.mean_count < LEAST_MEAN_COUNT {
            page.findings.push(Finding {
                title: "the limits of the chart are rough".to_owned(),
                items: vec![format!(
                    "the mean count is {}; it is usual to have at least {} (take larger samples)",
                    figure(chart.mean_count),
                    figure(LEAST_MEAN_COUNT)
                )],
            });
        }
        if let Some(trend) = ppk_trend(&item.values, limits)
            .filter(PpkTrend::at_risk)
            .filter(|_| !counts)
        {
            let from = trend.windows[trend.windows.len().saturating_sub(TREND_SHOWN)];
            page.findings.push(Finding {
                title: "the Ppk is falling and is heading for not capable".to_owned(),
                items: vec![
                    format!(
                        "the Ppk of {PPK_WINDOW} values at a time went from {} to {}",
                        figure(from),
                        figure(trend.latest)
                    ),
                    match trend.values_until_below {
                        Some(values) => format!(
                            "at this pace it is below {} in about {values} more values",
                            figure(CAPABLE_PPK)
                        ),
                        None => format!("it is below {} already", figure(CAPABLE_PPK)),
                    },
                ],
            });
        }
        if let Some(early) = early {
            page.findings.push(Finding {
                title: if counts {
                    "the limits are preliminary"
                } else {
                    "the capability is preliminary"
                }
                .to_owned(),
                items: vec![format!("{early}: the figures can still move a lot")],
            });
        }
        Ok(page)
    }
}

/// How many of the latest values the page lists; the wrong ones are listed however old.
const VALUES_SHOWN: usize = 30;

impl DemoApp {
    /// The values recorded on one assignment, the latest first, with the point each one is on
    /// the chart of individual values, so that a signal can be traced back to what was typed.
    fn values_table(&self, assignment: &str) -> Table {
        let through = self
            .view_position
            .unwrap_or_else(|| self.history.last_position());
        let mut point = 0;
        let mut rows = Vec::new();
        for value in recorded_values(&self.history, through)
            .into_iter()
            .filter(|value| value.assignment == assignment)
        {
            let charted = value.numeric.is_some() && value.wrong.is_none();
            if charted {
                point += 1;
            }
            rows.push((
                value.wrong.is_some(),
                TableRow {
                    id: assignment.to_owned(),
                    cells: vec![
                        Cell::text(value.reading.to_string()),
                        Cell::text(value.value),
                        Cell::text(if charted {
                            point.to_string()
                        } else {
                            "-".to_owned()
                        }),
                        Cell::text(value.basis),
                        Cell::text(value.reference),
                        Cell::text(value.gauge.unwrap_or_default()),
                        Cell::text(value.date.unwrap_or_default()),
                        Cell::text(value.sample.unwrap_or_default()),
                        match value.wrong {
                            Some(reason) => Cell::Pill(format!("wrong: {reason}"), Tone::Red),
                            None => Cell::Pill("counted".to_owned(), Tone::Green),
                        },
                    ],
                },
            ));
        }
        rows.reverse();
        Table {
            title: "Recorded values".to_owned(),
            columns: [
                "No.",
                "Value",
                "Point",
                "Basis",
                "Reference",
                "Gauge",
                "Date",
                "Part / batch",
                "Counted",
            ]
            .map(str::to_owned)
            .to_vec(),
            rows: rows
                .into_iter()
                .enumerate()
                .filter(|(at, (wrong, _))| *at < VALUES_SHOWN || *wrong)
                .map(|(_, (_, row))| row)
                .collect(),
        }
    }
}

fn view_label(chart: &ControlChart) -> String {
    match chart.kind {
        ChartKind::Individuals => "individual values".to_owned(),
        ChartKind::XbarR(size) | ChartKind::XbarS(size) => {
            format!("{} subgroups of {size}", chart.points.len())
        }
        ChartKind::Count => "counts of defects".to_owned(),
        ChartKind::Share => format!("{} samples, share defective", chart.points.len()),
        ChartKind::Defective => format!("{} samples, number defective", chart.points.len()),
        ChartKind::Rate => format!("{} samples, defects per unit", chart.points.len()),
    }
}

/// The main chart and the chart of the spread, and the points that break a rule on the main one.
fn charts_of(chart: &ControlChart) -> (Chart, Chart, Vec<Signal>) {
    let (main_title, spread_title) = match chart.kind {
        ChartKind::Individuals => (
            "Individual values".to_owned(),
            "Moving range of two".to_owned(),
        ),
        ChartKind::XbarR(size) => (
            format!("Means of subgroups of {size}"),
            "Range within the subgroups".to_owned(),
        ),
        ChartKind::XbarS(size) => (
            format!("Means of subgroups of {size}"),
            "Standard deviation within the subgroups".to_owned(),
        ),
        ChartKind::Count => (
            "Defects counted".to_owned(),
            "Moving range of two".to_owned(),
        ),
        ChartKind::Share => (
            "Share of defective units".to_owned(),
            "Moving range of two".to_owned(),
        ),
        ChartKind::Defective => (
            "Defective units in a sample".to_owned(),
            "Moving range of two".to_owned(),
        ),
        ChartKind::Rate => (
            "Defects per unit".to_owned(),
            "Moving range of two".to_owned(),
        ),
    };
    let line = |label: &str, value: f64, tone: Tone| ChartLine {
        label: label.to_owned(),
        value,
        tone,
    };
    let found = signals_each(&chart.points, chart.centre, |index| chart.limits_of(index));
    let spread_found = signals(
        &chart.spread,
        chart.spread_centre,
        chart.spread_upper,
        chart.spread_lower,
    );
    let mut spread_lines = vec![
        line("UCL", chart.spread_upper, Tone::Red),
        line("CL", chart.spread_centre, Tone::Blue),
    ];
    if chart.spread_lower > 0.0 {
        spread_lines.push(line("LCL", chart.spread_lower, Tone::Red));
    }
    (
        Chart {
            forecast: Vec::new(),
            graph: None,
            across: Vec::new(),
            title: main_title,
            points: chart.points.clone(),
            lines: vec![
                line("UCL", chart.upper, Tone::Red),
                line("CL", chart.centre, Tone::Blue),
                line("LCL", chart.lower, Tone::Red),
            ],
            flagged: found.iter().map(|signal| signal.index).collect(),
            bars: Vec::new(),
            labels: Vec::new(),
        },
        Chart {
            forecast: Vec::new(),
            graph: None,
            across: Vec::new(),
            title: spread_title,
            points: chart.spread.clone(),
            lines: spread_lines,
            flagged: spread_found
                .iter()
                .filter(|signal| signal.rule == crate::spc_model::Rule::BeyondLimit)
                .map(|signal| signal.index)
                .collect(),
            bars: Vec::new(),
            labels: Vec::new(),
        },
        found,
    )
}
