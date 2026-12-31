//! The type 1 studies on the MSA page: one gauge on one reference part, and for the one
//! selected its readings against the band it may use. Cg and Cgk are worked out when the page
//! is shown; nothing derived is stored.

use super::super::*;
use super::{field, rows};
use crate::msa_model::{
    parse_values, GaugeCapability, Type1, CAPABLE_GAUGE, TYPE1_SHARE, TYPE1_SPREAD,
    TYPE1_STUDY_TYPE, USUAL_TYPE1,
};
use crate::view_model::{Cell, Chart, ChartLine, Finding, Kpi, Page, Table, TableRow, Tone};

/// Small offsets and scatters need more digits than other figures.
fn fine(value: f64) -> String {
    let text = format!("{value:.5}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" || text.is_empty() {
        "0".to_owned()
    } else {
        text.to_owned()
    }
}

fn index(value: Option<f64>) -> String {
    value.map_or("-".to_owned(), |value| format!("{value:.2}"))
}

fn tone(found: &GaugeCapability) -> Tone {
    match found.reading() {
        "capable" => Tone::Green,
        "not capable" => Tone::Red,
        _ => Tone::Orange,
    }
}

pub(super) fn study_of(row: &Row) -> Result<Type1, String> {
    Type1::new(
        row.number("reference").unwrap_or(f64::NAN),
        row.number("tolerance").unwrap_or(0.0),
        parse_values(&field(Some(row), "values"))?,
    )
}

impl DemoApp {
    /// Adds the table of type 1 studies to the MSA page, and what the selected one says.
    /// True when `select` names one of them.
    pub(super) fn show_type1(
        &mut self,
        page: &mut Page,
        select: Option<&str>,
    ) -> Result<bool, String> {
        let studies = rows(&self.query_quality(TYPE1_STUDY_TYPE, None, None)?);
        if studies.is_empty() {
            return Ok(false);
        }
        let mut table_rows = Vec::new();
        let mut chosen = None;
        for row in &studies {
            let study = study_of(row)?;
            let found = study.capability();
            table_rows.push(TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(field(Some(row), "title")),
                    Cell::text(field(Some(row), "gauge")),
                    Cell::text(fine(study.reference)),
                    Cell::text(fine(study.tolerance)),
                    Cell::text(study.values.len().to_string()),
                    Cell::text(field(Some(row), "date")),
                    Cell::text(index(found.cg)),
                    Cell::text(index(found.cgk)),
                    Cell::Pill(found.reading().to_owned(), tone(&found)),
                ],
            });
            if select == Some(row.id.as_str()) {
                chosen = Some((row, study, found));
            }
        }
        page.tables.push(Table {
            title: "Type 1 studies: one gauge on one reference part".to_owned(),
            columns: [
                "ID",
                "Study",
                "Gauge",
                "Reference",
                "Tolerance",
                "Readings",
                "Date",
                "Cg",
                "Cgk",
                "Reading",
            ]
            .map(str::to_owned)
            .to_vec(),
            rows: table_rows,
        });
        let Some((row, study, found)) = chosen else {
            return Ok(false);
        };

        let kpi = |label: &str, value: String, foot: String, tone: Tone| Kpi {
            label: label.to_owned(),
            value,
            foot,
            tone,
        };
        let small = study.values.len() < USUAL_TYPE1;
        let said = format!(
            "{}{}",
            found.reading(),
            if small { ", small study" } else { "" }
        );
        page.kpis = vec![
            kpi("Cg", index(found.cg), said.clone(), tone(&found)),
            kpi("Cgk", index(found.cgk), said, tone(&found)),
            kpi(
                "Bias",
                fine(found.bias),
                format!("mean {} less the reference", fine(found.mean)),
                Tone::Blue,
            ),
            kpi(
                "Scatter",
                fine(found.std_dev),
                "standard deviation of the readings".to_owned(),
                Tone::Blue,
            ),
        ];

        let (low, high) = study.band();
        let line = |label: &str, value: f64, tone: Tone| ChartLine {
            label: label.to_owned(),
            value,
            tone,
        };
        page.charts = vec![Chart {
            forecast: Vec::new(),
            graph: None,
            across: Vec::new(),
            title: format!("Readings in {}", field(Some(row), "title")),
            points: study.values.clone(),
            lines: vec![
                line("Upper", high, Tone::Red),
                line("Reference", study.reference, Tone::Blue),
                line("Lower", low, Tone::Red),
            ],
            flagged: study
                .values
                .iter()
                .enumerate()
                .filter(|(_, value)| **value < low || **value > high)
                .map(|(at, _)| at)
                .collect(),
            bars: Vec::new(),
            labels: Vec::new(),
        }];

        let mut items = Vec::new();
        match (found.cg, found.cgk) {
            (Some(cg), Some(cgk)) => {
                if cg < CAPABLE_GAUGE {
                    items.push(format!(
                        "Cg is {cg:.2}, under {CAPABLE_GAUGE}: the readings scatter too much"
                    ));
                }
                if cgk < CAPABLE_GAUGE {
                    items.push(format!(
                        "Cgk is {cgk:.2}, under {CAPABLE_GAUGE}: the offset of {} from the reference counts too",
                        fine(found.bias)
                    ));
                }
            }
            _ => items.push(
                "every reading is the same: the gauge shows too coarsely to judge its scatter"
                    .to_owned(),
            ),
        }
        if let Some(step) = row.number("resolution") {
            if step > study.tolerance * 0.05 {
                items.push(format!(
                    "the resolution {} is coarser than 5% of the tolerance ({})",
                    fine(step),
                    fine(study.tolerance * 0.05)
                ));
            }
        }
        if !items.is_empty() {
            page.findings.push(Finding {
                title: "points to look at".to_owned(),
                items,
            });
        }
        if small {
            page.findings.push(Finding {
                title: "reduced confidence: a small study".to_owned(),
                items: vec![format!(
                    "{} readings; {USUAL_TYPE1} or more (often 50) is usual",
                    study.values.len()
                )],
            });
        }
        page.findings.push(Finding {
            title: "how it is worked out".to_owned(),
            items: vec![format!(
                "the gauge may use {}% of the tolerance: Cg = that / ({TYPE1_SPREAD} x scatter), Cgk = (half of it - bias) / ({} x scatter); capable from {CAPABLE_GAUGE}. Companies differ: check yours",
                TYPE1_SHARE * 100.0,
                TYPE1_SPREAD / 2.0
            )],
        });
        Ok(true)
    }
}
