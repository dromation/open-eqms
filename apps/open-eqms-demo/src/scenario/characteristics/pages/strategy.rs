//! The pages of PESTEL and SWOT: the items by category, the most important first.

use super::super::*;
use super::operations::{action, kpi, table};
use super::{field, rows};
use crate::strategy_model::{categories, ANALYSIS_ITEM_TYPE};
use crate::view_model::{Cell, Finding, Page, TableRow, Tone};

fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

impl DemoApp {
    pub(super) fn page_analysis(
        &mut self,
        method: &str,
        select: Option<&str>,
    ) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut items = rows(&self.query_quality(ANALYSIS_ITEM_TYPE, None, None)?)
            .into_iter()
            .filter(|item| item.text("method").as_deref() == Some(method))
            .collect::<Vec<_>>();
        items.sort_by(|a, b| {
            b.number("importance")
                .unwrap_or(0.0)
                .total_cmp(&a.number("importance").unwrap_or(0.0))
                .then_with(|| crate::ids::in_order(&a.id, &b.id))
        });
        if let Some(id) = select {
            if !items.iter().any(|item| item.id == id) {
                return Err(format!(
                    "{id} is not an item of the {} analysis",
                    method.to_uppercase()
                ));
            }
        }
        let important = items
            .iter()
            .filter(|item| item.number("importance").unwrap_or(0.0) >= 4.0)
            .count();
        let unowned = items
            .iter()
            .filter(|item| item.text("owner").is_none())
            .count();
        let (title, button, what) = if method == "pestel" {
            ("PESTEL", "New PESTEL factor", "The factors outside the organization: political, economic, social, technological, environmental, legal.")
        } else {
            (
                "SWOT",
                "New SWOT item",
                "Strengths and weaknesses inside, opportunities and threats outside.",
            )
        };
        let mut page = Page {
            id: method.to_owned(),
            title: title.to_owned(),
            description: what.to_owned(),
            actions: vec![
                action(button, "add-analysis-item"),
                action(
                    if method == "pestel" { "SWOT" } else { "PESTEL" },
                    if method == "pestel" {
                        "page swot"
                    } else {
                        "page pestel"
                    },
                ),
            ],
            kpis: vec![
                kpi("Items", items.len(), "recorded", Tone::Blue),
                kpi(
                    "Important",
                    important,
                    "weighed 4 or 5",
                    if important > 0 {
                        Tone::Orange
                    } else {
                        Tone::Green
                    },
                ),
                kpi(
                    "No owner",
                    unowned,
                    "nobody looks after them",
                    if unowned > 0 { Tone::Red } else { Tone::Green },
                ),
            ],
            charts: Vec::new(),
            tables: Vec::new(),
            detail: None,
            findings: Vec::new(),
        };
        let mut missing = Vec::new();
        for category in categories(method) {
            let of = items
                .iter()
                .filter(|item| item.text("category").as_deref() == Some(*category))
                .collect::<Vec<_>>();
            if of.is_empty() {
                missing.push(capital(category));
                continue;
            }
            let columns: &[&str] = if method == "pestel" {
                &[
                    "ID",
                    "Factor",
                    "Importance",
                    "Effect on us",
                    "Owner",
                    "Review",
                ]
            } else {
                &["ID", "Item", "Importance", "From factor", "Owner", "Review"]
            };
            page.tables.push(table(
                &capital(category),
                columns,
                of.iter()
                    .map(|item| TableRow {
                        id: item.id.clone(),
                        cells: vec![
                            Cell::Link(item.id.clone()),
                            Cell::text(field(Some(item), "title")),
                            Cell::text(format!("{:.0}", item.number("importance").unwrap_or(0.0))),
                            Cell::text(if method == "pestel" {
                                field(Some(item), "direction")
                            } else {
                                item.text("source").unwrap_or_default()
                            }),
                            Cell::text(field(Some(item), "owner")),
                            Cell::text(field(Some(item), "review")),
                        ],
                    })
                    .collect(),
            ));
        }
        if items.is_empty() {
            page.findings.push(Finding {
                title: format!("no item yet: use {button}, or add-analysis-item --method={method}"),
                items: Vec::new(),
            });
        } else if !missing.is_empty() {
            page.findings.push(Finding {
                title: "nothing recorded yet for".to_owned(),
                items: missing,
            });
        }
        Ok(page)
    }
}
