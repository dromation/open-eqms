//! Waste streams and disposal: what became of the scrap that production reported. Pieces
//! (scrap reports) and mass (waste records) are kept apart: a mass is measured and recorded
//! against a scrap report, never worked out from a number of pieces. Material that stays in
//! the plant (reuse, rework) is counted apart from what leaves it, so nothing is counted
//! twice as disposal.

use super::super::*;
use super::operations::{action, count, kpi, percent, progress, reason_words, table, totals_by};
use super::{field, rows};
use crate::operations_model::{stays_in_use, SCRAP_TYPE, WASTE_TYPE};
use crate::view_model::TableRow;
use crate::view_model::{Cell, DetailPanel, Finding, Page, Tone};

/// More than this share of the mass leaving the plant going to disposal is worth a look.
const DISPOSAL_WORTH_A_LOOK: f64 = 0.20;
/// More than this share is a finding.
const DISPOSAL_TOO_MUCH: f64 = 0.50;

fn kilograms(value: f64) -> String {
    // An empty sum is -0.0, which would be written "-0".
    let value = value + 0.0;
    if value.fract().abs() < 0.0005 {
        format!("{value:.0}")
    } else {
        format!("{value:.2}")
    }
}

impl DemoApp {
    pub(super) fn page_waste(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut scrap = rows(&self.query_quality(SCRAP_TYPE, None, None)?);
        scrap.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let waste = rows(&self.query_quality(WASTE_TYPE, None, None)?);
        // A picked waste record shows the scrap report it is of.
        let of_waste = select.and_then(|id| {
            waste
                .iter()
                .find(|record| record.id == id)
                .and_then(|record| record.text("scrap"))
        });
        let select = of_waste.as_deref().or(select);
        if let Some(id) = select {
            if !scrap.iter().any(|record| record.id == id) {
                return Err(format!("{id} is not a scrap report"));
            }
        }
        let of = |scrap_id: &str| {
            waste
                .iter()
                .filter(|record| record.text("scrap").as_deref() == Some(scrap_id))
                .collect::<Vec<_>>()
        };
        let mass = |records: &[&Row]| -> f64 {
            records
                .iter()
                .map(|record| record.number("mass_kg").unwrap_or(0.0))
                .sum()
        };
        let total = |kept: bool, disposal_only: bool| -> f64 {
            waste
                .iter()
                .filter(|record| {
                    let disposition = record.text("disposition").unwrap_or_default();
                    if disposal_only {
                        disposition == "disposal"
                    } else {
                        stays_in_use(&disposition) == kept
                    }
                })
                .map(|record| record.number("mass_kg").unwrap_or(0.0))
                .sum()
        };
        let leaving = total(false, false);
        let kept = total(true, false);
        let disposed = total(false, true);
        let undecided = scrap
            .iter()
            .filter(|record| of(&record.id).is_empty())
            .collect::<Vec<_>>();

        let scrap_rows = scrap
            .iter()
            .map(|record| {
                let records = of(&record.id);
                let mut dispositions = records
                    .iter()
                    .filter_map(|waste| waste.text("disposition"))
                    .collect::<Vec<_>>();
                dispositions.sort();
                dispositions.dedup();
                TableRow {
                    id: record.id.clone(),
                    cells: vec![
                        Cell::Link(record.id.clone()),
                        Cell::text(record.text("order").unwrap_or_default()),
                        Cell::text(count(record.number("quantity").unwrap_or(0.0))),
                        Cell::text(reason_words(&field(Some(record), "reason"))),
                        Cell::text(if records.is_empty() {
                            "-".to_owned()
                        } else {
                            format!("{} kg", kilograms(mass(&records)))
                        }),
                        if records.is_empty() {
                            Cell::Pill("none yet".to_owned(), Tone::Orange)
                        } else {
                            Cell::text(dispositions.join(", "))
                        },
                    ],
                }
            })
            .collect::<Vec<_>>();

        let mut page = Page {
            id: "waste".to_owned(),
            title: "Waste streams & disposal".to_owned(),
            description: "What became of the scrap: the mass that was measured, what leaves the plant and what stays in use."
                .to_owned(),
            actions: vec![
                action("Production", "page production"),
                action("Operations", "page operations"),
                action("Record waste", "record-waste"),
            ],
            kpis: vec![
                kpi("Scrap reports", scrap.len(), "pieces, from production", Tone::Blue),
                kpi(
                    "No disposition yet",
                    undecided.len(),
                    "scrap reports without a waste record",
                    if undecided.is_empty() {
                        Tone::Green
                    } else {
                        Tone::Orange
                    },
                ),
                kpi(
                    "Leaves the plant",
                    format!("{} kg", kilograms(leaving)),
                    "recycled, recovered or disposed",
                    Tone::Blue,
                ),
                kpi(
                    "Stays in use",
                    format!("{} kg", kilograms(kept)),
                    "reused or reworked, not waste",
                    Tone::Green,
                ),
                kpi(
                    "Disposed",
                    percent(disposed, leaving),
                    "of what leaves the plant",
                    if leaving <= 0.0 {
                        Tone::Blue
                    } else if disposed / leaving > DISPOSAL_TOO_MUCH {
                        Tone::Red
                    } else if disposed / leaving > DISPOSAL_WORTH_A_LOOK {
                        Tone::Orange
                    } else {
                        Tone::Green
                    },
                ),
            ],
            charts: Vec::new(),
            tables: vec![table(
                "Scrap reports and what became of them",
                &["ID", "Order", "Pieces", "Reason", "Mass", "Disposition"],
                scrap_rows,
            )],
            detail: None,
            findings: Vec::new(),
        };

        if !waste.is_empty() {
            let everything = kept + leaving;
            page.tables.push(table(
                "Mass by disposition",
                &["Disposition", "Mass (kg)", "Share", "Records"],
                totals_by(&waste, "disposition", "mass_kg")
                    .iter()
                    .map(|(disposition, kg, records)| TableRow {
                        id: disposition.clone(),
                        cells: vec![
                            Cell::text(disposition.clone()),
                            Cell::text(kilograms(*kg)),
                            Cell::text(progress(*kg, everything)),
                            Cell::text(records.to_string()),
                        ],
                    })
                    .collect(),
            ));
            page.tables.push(table(
                "Mass by waste stream",
                &["Stream", "Mass (kg)", "Records"],
                totals_by(&waste, "stream", "mass_kg")
                    .iter()
                    .map(|(stream, kg, records)| TableRow {
                        id: stream.clone(),
                        cells: vec![
                            Cell::text(stream.clone()),
                            Cell::text(kilograms(*kg)),
                            Cell::text(records.to_string()),
                        ],
                    })
                    .collect(),
            ));
        }

        if !waste.is_empty() {
            page.actions.push(action(
                crate::registers_model::CORRECT_LABEL,
                "set-record waste",
            ));
            page.tables.push(table(
                "Waste records",
                &[
                    "ID",
                    "Scrap report",
                    "Mass (kg)",
                    "Disposition",
                    "Stream",
                    "Contractor",
                ],
                waste
                    .iter()
                    .map(|record| TableRow {
                        id: record.id.clone(),
                        cells: vec![
                            Cell::Link(record.id.clone()),
                            Cell::text(field(Some(record), "scrap")),
                            Cell::text(kilograms(record.number("mass_kg").unwrap_or(0.0))),
                            Cell::text(field(Some(record), "disposition")),
                            Cell::text(field(Some(record), "stream")),
                            Cell::text(field(Some(record), "contractor")),
                        ],
                    })
                    .collect(),
            ));
        }

        if let Some(id) = select {
            let record = scrap
                .iter()
                .find(|record| record.id == id)
                .expect("checked");
            let mut fields = vec![
                ("Scrap report".to_owned(), Cell::text(id)),
                (
                    "Order".to_owned(),
                    Cell::text(record.text("order").unwrap_or_default()),
                ),
                (
                    "Pieces".to_owned(),
                    Cell::text(count(record.number("quantity").unwrap_or(0.0))),
                ),
                (
                    "Reason".to_owned(),
                    Cell::text(reason_words(&field(Some(record), "reason"))),
                ),
            ];
            for waste in of(id) {
                let mut text = format!(
                    "{} kg, {}, {}",
                    kilograms(waste.number("mass_kg").unwrap_or(0.0)),
                    field(Some(waste), "disposition"),
                    field(Some(waste), "stream")
                );
                if let Some(contractor) = waste.text("contractor") {
                    text.push_str(&format!(", taken away by {contractor}"));
                }
                fields.push((format!("Waste {}", waste.id), Cell::text(text)));
            }
            page.detail = Some(DetailPanel {
                title: format!("Scrap report {id}"),
                fields,
            });
        }

        if scrap.is_empty() {
            page.findings.push(Finding {
                title: "no scrap reported yet: use Report scrap on a production order".to_owned(),
                items: Vec::new(),
            });
        }
        if !undecided.is_empty() {
            page.findings.push(Finding {
                title: "scrap with no disposition: record what became of it".to_owned(),
                items: undecided
                    .iter()
                    .map(|record| {
                        format!(
                            "{}: {} pieces on {} ({})",
                            record.id,
                            count(record.number("quantity").unwrap_or(0.0)),
                            record.text("order").unwrap_or_default(),
                            reason_words(&field(Some(record), "reason"))
                        )
                    })
                    .collect(),
            });
        }
        if leaving > 0.0 && disposed / leaving > DISPOSAL_TOO_MUCH {
            page.findings.push(Finding {
                title: "most of what leaves the plant is disposed, not recycled or recovered"
                    .to_owned(),
                items: vec![format!(
                    "{} of {} kg: look at the waste hierarchy (reuse, rework, recycle, recovery, then disposal)",
                    kilograms(disposed),
                    kilograms(leaving)
                )],
            });
        }
        Ok(page)
    }
}
