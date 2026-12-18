//! The failure catalog pages: the library of failure patterns, for all areas or for one. A
//! pattern is compared with the failure modes written in FMEAs, by their words, so the page
//! shows which patterns are already used and which failures of the FMEAs the catalog lacks.

use super::super::*;
use super::operations::{action, kpi, table};
use super::{field, rows};
use crate::catalog_model::{area_name, area_of_page, CATALOG_AREAS, FAILURE_PATTERN_TYPE};
use crate::fmea_model::FAILURE_MODE_TYPE;
use crate::view_model::TableRow;
use crate::view_model::{Cell, DetailPanel, Finding, Page, Tone};

/// A severity of this or more is a failure that must not be missed.
const SEVERE: f64 = 9.0;

/// Words compared without case or surrounding space.
fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

impl DemoApp {
    pub(super) fn page_failure_catalog(
        &mut self,
        page_id: &str,
        select: Option<&str>,
    ) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let area = area_of_page(page_id);
        let mut all = rows(&self.query_quality(FAILURE_PATTERN_TYPE, None, None)?);
        all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let lines = rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?);
        let used_modes = lines
            .iter()
            .filter_map(|record| record.text("mode"))
            .collect::<Vec<_>>();
        // The lines of the FMEAs that come from a pattern: by the stored link, or by the same
        // words (a line written by hand before the catalog had the pattern).
        let lines_of = |pattern: &Row| {
            let mode = pattern.text("mode").unwrap_or_default();
            lines
                .iter()
                .filter(|line| {
                    line.text("pattern").as_deref() == Some(pattern.id.as_str())
                        || line.text("mode").is_some_and(|known| same(&known, &mode))
                })
                .map(|line| line.id.clone())
                .collect::<Vec<_>>()
        };
        let used = |pattern: &Row| !lines_of(pattern).is_empty();
        let shown = all
            .iter()
            .filter(|pattern| area.is_none_or(|area| pattern.text("area").as_deref() == Some(area)))
            .collect::<Vec<_>>();
        if let Some(id) = select {
            if !shown.iter().any(|pattern| pattern.id == id) {
                return Err(format!("{id} is not a failure pattern of this page"));
            }
        }

        let title = match area {
            Some(area) => format!("Failure catalog: {}", area_name(area)),
            None => "Failure catalog, all areas".to_owned(),
        };
        let covered = CATALOG_AREAS
            .iter()
            .filter(|(value, _, _)| {
                all.iter()
                    .any(|pattern| pattern.text("area").as_deref() == Some(*value))
            })
            .count();
        let severe = shown
            .iter()
            .filter(|pattern| pattern.number("severity").unwrap_or(0.0) >= SEVERE)
            .count();
        let in_use = shown.iter().filter(|pattern| used(pattern)).count();

        let mut page = Page {
            id: page_id.to_owned(),
            title,
            description: "Failure patterns by area: the failure, what it causes, its usual cause \
                          and severity. A failure is told once and reused by FMEA, 8D and claims."
                .to_owned(),
            actions: vec![
                action("Failure modes (FMEA)", "page failuremodes"),
                action("New catalog failure", "add-catalog-failure"),
                action("Use in FMEA", "use-catalog-failure"),
                action("Correct pattern", "set-catalog-failure"),
            ],
            kpis: vec![
                kpi("Patterns", shown.len(), "in this catalog", Tone::Blue),
                kpi(
                    "Areas covered",
                    format!("{covered} of {}", CATALOG_AREAS.len()),
                    "with at least one pattern",
                    if covered == CATALOG_AREAS.len() {
                        Tone::Green
                    } else {
                        Tone::Orange
                    },
                ),
                kpi(
                    "Severe",
                    severe,
                    "severity 9 or 10",
                    if severe > 0 { Tone::Red } else { Tone::Green },
                ),
                kpi(
                    "Used in an FMEA",
                    format!("{in_use} of {}", shown.len()),
                    "taken into a failure mode, or named the same",
                    Tone::Blue,
                ),
            ],
            charts: Vec::new(),
            tables: vec![table(
                "Failure patterns",
                &[
                    "ID",
                    "Area",
                    "Failure mode",
                    "Effect",
                    "Usual cause",
                    "Severity",
                    "FMEA",
                ],
                shown
                    .iter()
                    .map(|pattern| TableRow {
                        id: pattern.id.clone(),
                        cells: vec![
                            Cell::Link(pattern.id.clone()),
                            Cell::text(area_name(&pattern.text("area").unwrap_or_default())),
                            Cell::text(pattern.text("mode").unwrap_or_default()),
                            Cell::text(pattern.text("effect").unwrap_or_default()),
                            Cell::text(pattern.text("cause").unwrap_or_else(|| "-".to_owned())),
                            Cell::Pill(
                                format!("{:.0}", pattern.number("severity").unwrap_or(0.0)),
                                if pattern.number("severity").unwrap_or(0.0) >= SEVERE {
                                    Tone::Red
                                } else {
                                    Tone::Blue
                                },
                            ),
                            if used(pattern) {
                                Cell::Pill(
                                    format!("used in {}", lines_of(pattern).len()),
                                    Tone::Green,
                                )
                            } else {
                                Cell::Pill("not used yet".to_owned(), Tone::Orange)
                            },
                        ],
                    })
                    .collect(),
            )],
            detail: None,
            findings: Vec::new(),
        };

        if area.is_none() && !all.is_empty() {
            page.tables.push(table(
                "By area",
                &["Area", "Patterns", "Severe"],
                CATALOG_AREAS
                    .iter()
                    .map(|(value, _, name)| {
                        let of_area = all
                            .iter()
                            .filter(|pattern| pattern.text("area").as_deref() == Some(*value))
                            .collect::<Vec<_>>();
                        TableRow {
                            id: (*value).to_owned(),
                            cells: vec![
                                Cell::text(*name),
                                Cell::text(of_area.len().to_string()),
                                Cell::text(
                                    of_area
                                        .iter()
                                        .filter(|pattern| {
                                            pattern.number("severity").unwrap_or(0.0) >= SEVERE
                                        })
                                        .count()
                                        .to_string(),
                                ),
                            ],
                        }
                    })
                    .collect(),
            ));
        }

        if let Some(id) = select {
            let pattern = shown
                .iter()
                .find(|pattern| pattern.id == id)
                .expect("checked");
            page.detail = Some(DetailPanel {
                title: format!("Failure pattern {id}"),
                fields: vec![
                    (
                        "Area".to_owned(),
                        Cell::text(area_name(&pattern.text("area").unwrap_or_default())),
                    ),
                    (
                        "Failure mode".to_owned(),
                        Cell::text(pattern.text("mode").unwrap_or_default()),
                    ),
                    (
                        "Effect".to_owned(),
                        Cell::text(pattern.text("effect").unwrap_or_default()),
                    ),
                    (
                        "Usual cause".to_owned(),
                        Cell::text(field(Some(pattern), "cause")),
                    ),
                    (
                        "Usual severity".to_owned(),
                        Cell::text(field(Some(pattern), "severity")),
                    ),
                    (
                        "In an FMEA".to_owned(),
                        Cell::text(if used(pattern) {
                            lines_of(pattern).join(", ")
                        } else {
                            "not analysed in any FMEA yet".to_owned()
                        }),
                    ),
                ],
            });
        }

        if shown.is_empty() {
            page.findings.push(Finding {
                title: "no failure pattern here yet: use New catalog failure".to_owned(),
                items: Vec::new(),
            });
        }
        let unused = shown
            .iter()
            .filter(|pattern| !used(pattern))
            .filter(|pattern| pattern.number("severity").unwrap_or(0.0) >= SEVERE)
            .map(|pattern| {
                format!(
                    "{}: {} (severity {})",
                    pattern.id,
                    pattern.text("mode").unwrap_or_default(),
                    field(Some(pattern), "severity")
                )
            })
            .collect::<Vec<_>>();
        if !unused.is_empty() {
            page.findings.push(Finding {
                title: "severe failures that no FMEA analyses yet".to_owned(),
                items: unused,
            });
        }
        // The failures the FMEAs name that the catalog does not hold, so they are told twice.
        if area.is_none() {
            let mut missing = used_modes
                .iter()
                .filter(|mode| {
                    !all.iter()
                        .any(|pattern| pattern.text("mode").is_some_and(|known| same(&known, mode)))
                })
                .cloned()
                .collect::<Vec<_>>();
            missing.sort();
            missing.dedup();
            if !missing.is_empty() && !all.is_empty() {
                page.findings.push(Finding {
                    title: "failure modes of the FMEAs that the catalog does not hold".to_owned(),
                    items: missing,
                });
            }
        }
        Ok(page)
    }
}
