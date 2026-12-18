//! Predictions from what was recorded: where the values of each characteristic are heading and
//! how many claims are to be expected, always with the range and with how the same reading did
//! on the latest values. The arithmetic is in `crate::forecast`.

use super::super::*;
use super::{by_id, field};
use crate::asset_model::ASSET_OBJECT_TYPE_NAME;
use crate::forecast::{checked, outlook, reaches_limit, recurrence, LEAST_VALUES};
use crate::operations_model::DOWNTIME_TYPE;
use crate::spc_model::{figure, parse_requirement};
use crate::view_model::{
    Cell, Chart, ChartLine, Finding, Kpi, Page, PageAction, Table, TableRow, Tone,
};

/// How many values ahead are shown, how many of the latest are drawn and how near a limit
/// has to be to count as heading for it.
const AHEAD: usize = 5;
const DRAWN: usize = 40;
const SOON: usize = 20;

struct Heading {
    id: String,
    name: String,
    place: String,
    requirement: String,
    values: Vec<f64>,
}

impl DemoApp {
    pub(super) fn page_predictions(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let values = self.numeric_values()?;
        let assignments = by_id(rows(&self.query_quality(ASSIGNMENT_TYPE, None, None)?));
        let characteristics = by_id(rows(&self.query_quality(
            CHARACTERISTIC_TYPE,
            None,
            None,
        )?));
        let subjects = by_id(rows(&self.query_quality(SUBJECT_TYPE, None, None)?));
        let all = values
            .into_iter()
            .filter_map(|(id, values)| {
                let assignment = assignments.get(&id)?;
                let characteristic = characteristics.get(&assignment.text("characteristic")?);
                let subject = subjects.get(&assignment.text("subject")?);
                Some(Heading {
                    name: field(characteristic, "name"),
                    place: field(subject, "name"),
                    requirement: field(Some(assignment), "requirement"),
                    id,
                    values,
                })
            })
            .collect::<Vec<_>>();
        let (series, short): (Vec<_>, Vec<_>) = all
            .into_iter()
            .partition(|item| item.values.len() >= LEAST_VALUES);

        let (mut table_rows, mut trending, mut soon) = (Vec::new(), 0, 0);
        for item in &series {
            let Some(found) = outlook(&item.values, AHEAD) else {
                continue;
            };
            let limits = parse_requirement(&item.requirement);
            let reached = reaches_limit(&item.values, limits).filter(|(more, _)| *more <= SOON);
            trending += usize::from(found.trending);
            soon += usize::from(reached.is_some());
            let last = found.ahead[AHEAD - 1];
            let latest = item.values[item.values.len() - 1];
            let outside = limits.upper.is_some_and(|upper| latest > upper + 1e-9)
                || limits.lower.is_some_and(|lower| latest < lower - 1e-9);
            let verdict = match reached {
                _ if outside => Cell::Pill("outside now".to_owned(), Tone::Red),
                Some((more, upper)) => Cell::Pill(
                    format!(
                        "{} limit in about {more}",
                        if upper { "upper" } else { "lower" }
                    ),
                    Tone::Red,
                ),
                None if item.requirement.is_empty() => Cell::text("no limit"),
                None => Cell::Pill("not heading out".to_owned(), Tone::Green),
            };
            table_rows.push(TableRow {
                id: item.id.clone(),
                cells: vec![
                    Cell::Link(item.id.clone()),
                    Cell::text(item.name.clone()),
                    Cell::text(item.place.clone()),
                    verdict,
                    Cell::text(figure(last.value)),
                    Cell::text(format!("{} to {}", figure(last.low), figure(last.high))),
                    Cell::text(if found.trending {
                        figure(found.slope)
                    } else {
                        "no trend".to_owned()
                    }),
                    Cell::text(figure(latest)),
                    Cell::text(item.values.len().to_string()),
                    Cell::text(checked(&item.values).map_or_else(
                        || "too few to check".to_owned(),
                        |(inside, of)| format!("{inside} of {of} inside"),
                    )),
                ],
            });
        }

        let kpi = |label: &str, value: usize, foot: &str, tone: Tone| Kpi {
            label: label.to_owned(),
            value: value.to_string(),
            foot: foot.to_owned(),
            tone,
        };
        let mut page = Page {
            id: "predictions".to_owned(),
            title: "Predictions".to_owned(),
            description: "A straight line through recorded values, with the 95 % range of what \
                          comes next. It warns; it decides nothing."
                .to_owned(),
            actions: Vec::new(),
            kpis: vec![
                kpi(
                    "Heading out",
                    soon,
                    "reach a limit within 20 values",
                    if soon > 0 { Tone::Red } else { Tone::Green },
                ),
                kpi(
                    "With a trend",
                    trending,
                    "more than the scatter",
                    Tone::Blue,
                ),
                kpi(
                    "Too few values",
                    short.len(),
                    "at least 8 are needed",
                    Tone::Blue,
                ),
            ],
            charts: Vec::new(),
            tables: vec![Table {
                title: format!("Characteristics: what is expected in {AHEAD} more values"),
                columns: [
                    "ID",
                    "Characteristic",
                    "Element",
                    "Limit",
                    "Expected",
                    "Range",
                    "Change per value",
                    "Latest",
                    "Values",
                    "Checked",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail: None,
            findings: Vec::new(),
        };

        let mut unable = Vec::new();
        let chosen = match select {
            Some(id) if assignments.contains_key(id) => {
                let found = series.iter().find(|item| item.id == id);
                if found.is_none() {
                    unable.push(format!(
                        "{id}: a prediction needs {LEAST_VALUES} recorded numeric values"
                    ));
                }
                found
            }
            // A machine picked in the second table; the chart stays the first one.
            Some(id) if self.is_asset(id) => series.first(),
            Some(id) => return Err(format!("{id} is not an assignment of a characteristic")),
            None => series.first(),
        };
        if series.is_empty() {
            unable.push(format!(
                "no characteristic has {LEAST_VALUES} recorded values yet (Record a value)"
            ));
        }
        if let Some(item) = chosen {
            if let Some(found) = outlook(&item.values, AHEAD) {
                let limits = parse_requirement(&item.requirement);
                let drawn = &item.values[item.values.len().saturating_sub(DRAWN)..];
                let line = |label: &str, value: Option<f64>| {
                    value.map(|value| ChartLine {
                        label: label.to_owned(),
                        value,
                        tone: Tone::Red,
                    })
                };
                page.charts.push(Chart {
                    title: format!(
                        "{} @ {}: recorded, and dashed what is expected",
                        item.name, item.place
                    ),
                    points: drawn.to_vec(),
                    lines: [line("max", limits.upper), line("min", limits.lower)]
                        .into_iter()
                        .flatten()
                        .collect(),
                    flagged: drawn
                        .iter()
                        .enumerate()
                        .filter(|(_, value)| {
                            limits.upper.is_some_and(|upper| **value > upper + 1e-9)
                                || limits.lower.is_some_and(|lower| **value < lower - 1e-9)
                        })
                        .map(|(index, _)| index)
                        .collect(),
                    bars: Vec::new(),
                    labels: Vec::new(),
                    forecast: found.ahead,
                    graph: None,
                    across: Vec::new(),
                });
                page.actions.push(PageAction {
                    label: "Control chart".to_owned(),
                    command: format!("page spc --select={}", item.id),
                });
                page.actions.push(PageAction {
                    label: "Record value".to_owned(),
                    command: format!("record-value {}", item.id),
                });
            }
        }

        // The claims: how many are to be expected if they keep coming as they did.
        let claims = self.read_claims()?;
        if let Some(chart) = super::claims::accumulation(&claims) {
            if chart.forecast.is_empty() {
                unable.push("claims: a prediction needs six months of claims".to_owned());
            } else {
                page.charts.push(chart);
            }
        }
        let (stops, undated) = self.breakdown_outlook()?;
        if !stops.is_empty() {
            page.tables.push(Table {
                title: "Machines: when the next breakdown is to be expected".to_owned(),
                columns: [
                    "ID",
                    "Machine",
                    "Days with a breakdown",
                    "Days between",
                    "Last",
                    "Expected next",
                    "Seen so far",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: stops,
            });
        }
        unable.extend(undated);
        if !unable.is_empty() {
            page.findings.push(Finding {
                title: "predictions not possible yet".to_owned(),
                items: unable,
            });
        }
        Ok(page)
    }

    /// For each machine that broke down on three or more days: when the next time is to be
    /// expected. The second list says why a machine that has broken down is not in the first.
    pub(super) fn breakdown_outlook(&mut self) -> Result<(Vec<TableRow>, Vec<String>), String> {
        let mut machines = BTreeMap::<String, (Vec<i64>, usize)>::new();
        for stop in rows(&self.query_quality(DOWNTIME_TYPE, None, None)?) {
            if stop.text("reason").as_deref() != Some("breakdown") {
                continue;
            }
            let Some(machine) = stop.text("machine") else {
                continue;
            };
            let entry = machines.entry(machine).or_default();
            let date = stop.text("date").unwrap_or_default();
            match crate::calendar::parts(&date) {
                Some((year, month, day)) => entry
                    .0
                    .push(crate::calendar::days_from_civil(year, month, day)),
                None => entry.1 += 1,
            }
        }
        let date = |day: i64| {
            let (year, month, day) = crate::calendar::civil_from_days(day);
            crate::calendar::iso(year, month, day)
        };
        let (mut table_rows, mut not_yet) = (Vec::new(), Vec::new());
        for (id, (days, without_date)) in machines {
            let name = self
                .fetch_object(ASSET_OBJECT_TYPE_NAME, &id)?
                .text("identity_label")
                .unwrap_or_default();
            let Some(found) = recurrence(&days) else {
                not_yet.push(format!(
                    "{name}: a prediction needs breakdowns on three dated days{}",
                    if without_date > 0 {
                        format!(" ({without_date} reported without a date)")
                    } else {
                        String::new()
                    }
                ));
                continue;
            };
            table_rows.push(TableRow {
                id: id.clone(),
                cells: vec![
                    Cell::Link(id),
                    Cell::text(name),
                    Cell::text(found.times.to_string()),
                    Cell::text(figure(found.every)),
                    Cell::text(date(found.last)),
                    Cell::text(date(found.expected)),
                    Cell::text(format!(
                        "{} to {}",
                        date(found.earliest),
                        date(found.latest)
                    )),
                ],
            });
        }
        Ok((table_rows, not_yet))
    }
}
