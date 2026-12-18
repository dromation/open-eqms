//! The pages Functions and Poka-Yoke of the FMEA, as Open FMEA has them.

use super::super::*;
use super::operations::{action, kpi, table};
use super::{field, rows};
use crate::fmea_model::{FAILURE_MODE_TYPE, FUNCTION_TYPE, POKA_YOKE_TYPE};
use crate::view_model::TableRow;
use crate::view_model::{Cell, DetailPanel, Finding, Page, Tone};

impl DemoApp {
    pub fn page_functions(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut all = rows(&self.query_quality(FUNCTION_TYPE, None, None)?);
        all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let active = all
            .iter()
            .filter(|row| field(Some(row), "status") == "active")
            .count();
        let detail = match select.or_else(|| all.first().map(|row| row.id.as_str())) {
            Some(id) => {
                let row = all
                    .iter()
                    .find(|row| row.id == id)
                    .ok_or_else(|| format!("{id} is not a function"))?;
                Some(DetailPanel {
                    title: format!("Function {id}"),
                    fields: vec![
                        ("Function".to_owned(), Cell::text(field(Some(row), "name"))),
                        (
                            "Element".to_owned(),
                            Cell::text(field(Some(row), "element")),
                        ),
                        ("Status".to_owned(), Cell::pill(field(Some(row), "status"))),
                    ],
                })
            }
            None => None,
        };
        let mut page = Page {
            id: "functions".to_owned(),
            title: "Functions".to_owned(),
            description: "What the product or the process has to do; the failure modes of the FMEA are the ways it fails to.".to_owned(),
            actions: vec![
                action("New function", "add-function"),
                action("Function status", "set-function-status"),
            ],
            kpis: vec![
                kpi("Functions", all.len(), "all", Tone::Blue),
                kpi("Active", active, "in use", Tone::Green),
                kpi("Retired", all.len() - active, "no longer needed", Tone::Orange),
            ],
            charts: Vec::new(),
            tables: vec![table(
                "Functions",
                &["ID", "Function", "Element", "Status"],
                all.iter()
                    .map(|row| TableRow {
                        id: row.id.clone(),
                        cells: vec![
                            Cell::Link(row.id.clone()),
                            Cell::text(field(Some(row), "name")),
                            Cell::text(field(Some(row), "element")),
                            Cell::pill(field(Some(row), "status")),
                        ],
                    })
                    .collect(),
            )],
            detail,
            findings: Vec::new(),
        };
        if all.is_empty() {
            page.findings.push(Finding {
                title: "no function yet: use New function".to_owned(),
                items: Vec::new(),
            });
        }
        Ok(page)
    }

    pub fn page_poka_yoke(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut all = rows(&self.query_quality(POKA_YOKE_TYPE, None, None)?);
        all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let modes = rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?);
        let mode_label = |id: &str| {
            modes
                .iter()
                .find(|mode| mode.id == id)
                .map(|mode| format!("{id} {}", field(Some(mode), "mode")))
                .unwrap_or_else(|| id.to_owned())
        };
        let count = |status: &str| {
            all.iter()
                .filter(|row| field(Some(row), "status") == status)
                .count()
        };
        let detail = match select.or_else(|| all.first().map(|row| row.id.as_str())) {
            Some(id) => {
                let row = all
                    .iter()
                    .find(|row| row.id == id)
                    .ok_or_else(|| format!("{id} is not a poka-yoke"))?;
                Some(DetailPanel {
                    title: format!("Poka-yoke {id}"),
                    fields: vec![
                        ("Name".to_owned(), Cell::text(field(Some(row), "name"))),
                        (
                            "Kind".to_owned(),
                            Cell::text(field(Some(row), "kind").replace('_', " ")),
                        ),
                        (
                            "Failure mode".to_owned(),
                            Cell::text(mode_label(&field(Some(row), "failure_mode"))),
                        ),
                        ("Cause".to_owned(), Cell::text(field(Some(row), "cause"))),
                        (
                            "Mechanism".to_owned(),
                            Cell::text(field(Some(row), "mechanism")),
                        ),
                        (
                            "Reaction".to_owned(),
                            Cell::text(field(Some(row), "reaction")),
                        ),
                        ("Status".to_owned(), Cell::pill(field(Some(row), "status"))),
                        (
                            "Effectiveness target".to_owned(),
                            Cell::text(
                                row.number("target")
                                    .map_or(String::new(), |t| format!("{t:.0} %")),
                            ),
                        ),
                    ],
                })
            }
            None => None,
        };
        let mut page = Page {
            id: "pokayoke".to_owned(),
            title: "Poka-Yoke".to_owned(),
            description: "Mistake-proofing against the failure modes of the FMEA: how it prevents or detects, and how far it is built.".to_owned(),
            actions: vec![
                action("New poka-yoke", "add-poka-yoke"),
                action("Poka-yoke status", "set-poka-yoke-status"),
            ],
            kpis: vec![
                kpi("Poka-yoke", all.len(), "all", Tone::Blue),
                kpi("Proposed or planned", count("proposed") + count("planned"), "not built", Tone::Orange),
                kpi("Implemented", count("implemented"), "not yet verified", Tone::Blue),
                kpi("Verified", count("verified"), "proved to work", Tone::Green),
            ],
            charts: Vec::new(),
            tables: vec![table(
                "Poka-yoke",
                &["ID", "Name", "Kind", "Failure mode", "Mechanism", "Reaction", "Status"],
                all.iter()
                    .map(|row| TableRow {
                        id: row.id.clone(),
                        cells: vec![
                            Cell::Link(row.id.clone()),
                            Cell::text(field(Some(row), "name")),
                            Cell::text(field(Some(row), "kind").replace('_', " ")),
                            Cell::text(mode_label(&field(Some(row), "failure_mode"))),
                            Cell::text(field(Some(row), "mechanism")),
                            Cell::text(field(Some(row), "reaction")),
                            Cell::pill(field(Some(row), "status")),
                        ],
                    })
                    .collect(),
            )],
            detail,
            findings: Vec::new(),
        };
        if all.is_empty() {
            page.findings.push(Finding {
                title: "no poka-yoke yet: use New poka-yoke against a failure mode".to_owned(),
                items: Vec::new(),
            });
        }
        let unguarded = modes
            .iter()
            .filter(|mode| mode.number("severity").unwrap_or(0.0) >= 9.0)
            .filter(|mode| {
                !all.iter()
                    .any(|row| row.text("failure_mode").as_deref() == Some(mode.id.as_str()))
            })
            .map(|mode| {
                format!(
                    "{} (severity {})",
                    mode_label(&mode.id),
                    field(Some(mode), "severity")
                )
            })
            .collect::<Vec<_>>();
        if !unguarded.is_empty() {
            page.findings.push(Finding {
                title: "severe failure modes (severity 9 or 10) with no poka-yoke".to_owned(),
                items: unguarded,
            });
        }
        let unverified = all
            .iter()
            .filter(|row| field(Some(row), "status") == "implemented")
            .map(|row| format!("{} {}", row.id, field(Some(row), "name")))
            .collect::<Vec<_>>();
        if !unverified.is_empty() {
            page.findings.push(Finding {
                title: "poka-yoke built but not verified".to_owned(),
                items: unverified,
            });
        }
        Ok(page)
    }
}
