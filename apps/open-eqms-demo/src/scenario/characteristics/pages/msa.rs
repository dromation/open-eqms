//! Measurement system analysis: the Gage R&R studies that were recorded, and for the one
//! selected its repeatability, reproducibility, part variation and categories, worked out
//! by `msa_model` when the page is shown. Nothing derived is stored.

use super::super::*;
use super::{by_id, field, rows};
use crate::msa_model::{gage_rr, parse_values, reading, GageRr, Study, MSA_STUDY_TYPE};
use crate::quality_model::CONTROL_TYPE;
use crate::spc_model::figure;
use crate::view_model::{
    Cell, Chart, ChartLine, Finding, Kpi, Page, PageAction, Table, TableRow, Tone,
};

fn tone_of(percent: f64) -> Tone {
    match reading(percent) {
        "acceptable" => Tone::Green,
        "conditional" => Tone::Orange,
        _ => Tone::Red,
    }
}

fn percent(value: f64) -> String {
    format!("{}%", figure((value * 10.0).round() / 10.0))
}

/// The study a record holds.
pub(super) fn study_of(row: &Row) -> Result<Study, String> {
    let whole = |name: &str| row.number(name).unwrap_or(0.0) as usize;
    Study::new(
        whole("appraisers"),
        whole("parts"),
        whole("trials"),
        parse_values(&field(Some(row), "values"))?,
    )
}

/// A bar of `|` for a share of the total, one per five per cent.
fn bar(percent: f64) -> String {
    "|".repeat((percent / 5.0).round().max(0.0) as usize)
}

impl DemoApp {
    pub(super) fn page_msa(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let studies = rows(&self.query_quality(MSA_STUDY_TYPE, None, None)?);
        let controls = by_id(rows(&self.query_quality(CONTROL_TYPE, None, None)?));
        let mut table_rows = Vec::new();
        let mut chosen = None;
        for row in &studies {
            let study = study_of(row)?;
            let found = gage_rr(&study);
            let share = found.percent(found.grr);
            let control_id = field(Some(row), "control");
            let gauge = controls
                .get(&control_id)
                .map(|control| format!("{} {}", control.id, field(Some(control), "technique")))
                .unwrap_or_else(|| "-".to_owned());
            table_rows.push(TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(field(Some(row), "title")),
                    Cell::text(gauge),
                    Cell::text(format!(
                        "{} x {} x {}",
                        study.appraisers, study.parts, study.trials
                    )),
                    Cell::text(field(Some(row), "date")),
                    Cell::text(percent(share)),
                    Cell::text(found.categories.map_or("-".to_owned(), |n| n.to_string())),
                    Cell::Pill(reading(share).to_owned(), tone_of(share)),
                ],
            });
            if select == Some(row.id.as_str()) || (select == Some(control_id.as_str())) {
                chosen = Some((row, study, found));
            }
        }
        let mut page = Page {
            id: "msa".to_owned(),
            title: "MSA: Gage R&R".to_owned(),
            description: "Measurement system analysis by the average and range method: how \
                          much of what is measured is the gauge and the people, not the part."
                .to_owned(),
            actions: vec![
                PageAction {
                    label: "New study".to_owned(),
                    command: "add-msa-study".to_owned(),
                },
                PageAction {
                    label: "Measure study".to_owned(),
                    command: "measure-study".to_owned(),
                },
                PageAction {
                    label: "Type 1 study".to_owned(),
                    command: "measure-type1".to_owned(),
                },
                PageAction {
                    label: "Attribute study".to_owned(),
                    command: "measure-attribute".to_owned(),
                },
                PageAction {
                    label: "New gauge".to_owned(),
                    command: "add-equipment --class=measuring_equipment".to_owned(),
                },
            ],
            kpis: Vec::new(),
            charts: Vec::new(),
            tables: vec![Table {
                title: "Studies".to_owned(),
                columns: [
                    "ID",
                    "Study",
                    "Control",
                    "Appraisers x parts x trials",
                    "Date",
                    "GRR",
                    "Categories",
                    "Reading",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail: None,
            findings: Vec::new(),
        };
        if studies.is_empty() {
            page.findings.push(Finding {
                title: "no study yet: use New study, or add-msa-study".to_owned(),
                items: Vec::new(),
            });
        }
        let one_gauge =
            self.show_type1(&mut page, select)? | self.show_attribute(&mut page, select)?;
        if page.tables.iter().any(|table| !table.rows.is_empty()) {
            page.actions.push(PageAction {
                label: "PDF report".to_owned(),
                command: "report record".to_owned(),
            });
        }
        if let Some(id) = select {
            if chosen.is_none() && !one_gauge {
                return Err(format!("{id} is not a measurement system study"));
            }
        }
        let Some((row, study, found)) = chosen else {
            return Ok(page);
        };

        let share = found.percent(found.grr);
        let kpi = |label: &str, value: String, foot: &str, tone: Tone| Kpi {
            label: label.to_owned(),
            value,
            foot: foot.to_owned(),
            tone,
        };
        let tolerance = row.number("tolerance");
        // A smaller study than the usual one says so beside its result (PRS-000 44.3).
        let reduced = study.reduced();
        let said = match reduced {
            Some(_) => format!("{}, small study", reading(share)),
            None => reading(share).to_owned(),
        };
        page.kpis = vec![
            kpi("GRR", percent(share), &said, tone_of(share)),
            kpi(
                "Repeatability",
                percent(found.percent(found.equipment)),
                "the gauge, same person",
                Tone::Blue,
            ),
            kpi(
                "Reproducibility",
                percent(found.percent(found.appraiser)),
                "between people",
                Tone::Blue,
            ),
            kpi(
                "Part to part",
                percent(found.percent(found.part)),
                "what should vary",
                Tone::Blue,
            ),
            kpi(
                "Categories",
                found.categories.map_or("-".to_owned(), |n| n.to_string()),
                "5 or more is needed",
                match found.categories {
                    Some(n) if n >= 5 => Tone::Green,
                    Some(_) => Tone::Red,
                    None => Tone::Blue,
                },
            ),
        ];
        if let Some(tolerance) = tolerance {
            if let Some(of_tolerance) = found.percent_of_tolerance(tolerance) {
                page.kpis.push(kpi(
                    "Of tolerance",
                    percent(of_tolerance),
                    reading(of_tolerance),
                    tone_of(of_tolerance),
                ));
            }
        }

        page.charts = vec![range_chart(&found)];
        page.tables.push(Table {
            title: format!("Variation in {}", field(Some(row), "title")),
            columns: ["Source", "Standard deviation", "Of the total", ""]
                .map(str::to_owned)
                .to_vec(),
            rows: [
                ("Repeatability (gauge)", found.equipment),
                ("Reproducibility (people)", found.appraiser),
                ("Gage R&R", found.grr),
                ("Part to part", found.part),
                ("Total", found.total),
            ]
            .into_iter()
            .map(|(name, value)| TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::text(name),
                    Cell::text(figure(value)),
                    Cell::text(percent(found.percent(value))),
                    Cell::text(bar(found.percent(value))),
                ],
            })
            .collect(),
        });

        let mut items = Vec::new();
        if share > 30.0 {
            items.push(format!(
                "GRR is {}: the measurement system is not acceptable (over 30%)",
                percent(share)
            ));
        } else if share >= 10.0 {
            items.push(format!(
                "GRR is {}: acceptable only for some uses (10% to 30%)",
                percent(share)
            ));
        }
        if found.categories.is_some_and(|n| n < 5) {
            let n = found.categories.unwrap_or(0);
            items.push(format!(
                "{n} {}: the system cannot tell the parts apart well enough (5 needed)",
                if n == 1 { "category" } else { "categories" }
            ));
        }
        for (index, range) in found.ranges.iter().enumerate() {
            if *range > found.range_limit {
                items.push(format!(
                    "appraiser {} part {}: the trials differ by {}, over the limit {}; check that reading",
                    index / study.parts + 1,
                    index % study.parts + 1,
                    figure(*range),
                    figure(found.range_limit)
                ));
            }
        }
        if !items.is_empty() {
            page.findings.push(Finding {
                title: "points to look at".to_owned(),
                items,
            });
        }
        if let Some(reduced) = reduced {
            page.findings.push(Finding {
                title: "reduced confidence: a small study".to_owned(),
                items: vec![reduced],
            });
        }
        Ok(page)
    }
}

/// The range of the trials of each appraiser and part, with its average and upper limit.
fn range_chart(found: &GageRr) -> Chart {
    let line = |label: &str, value: f64, tone: Tone| ChartLine {
        label: label.to_owned(),
        value,
        tone,
    };
    Chart {
        forecast: Vec::new(),
        graph: None,
        across: Vec::new(),
        title: "Range of the trials, appraiser by appraiser, part by part".to_owned(),
        points: found.ranges.clone(),
        lines: vec![
            line("UCL", found.range_limit, Tone::Red),
            line("Average", found.average_range, Tone::Blue),
        ],
        flagged: found
            .ranges
            .iter()
            .enumerate()
            .filter(|(_, range)| **range > found.range_limit)
            .map(|(index, _)| index)
            .collect(),
        bars: Vec::new(),
        labels: Vec::new(),
    }
}
