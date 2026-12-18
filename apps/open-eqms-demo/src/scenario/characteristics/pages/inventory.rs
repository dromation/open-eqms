//! Stock by lot, oldest first, with the lot to issue next and the issues that broke the order.

use super::super::*;
use super::operations::{action, count, kpi, table};
use super::{field, rows};
use crate::claims_model::CLAIM_TYPE;
use crate::operations_model::{LOT_ISSUE_TYPE, LOT_TYPE};
use crate::view_model::{Cell, Finding, Page, TableRow, Tone};

impl DemoApp {
    pub(super) fn page_inventory(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut lots = rows(&self.query_quality(LOT_TYPE, None, None)?);
        lots.sort_by_key(|lot| {
            (
                field(Some(lot), "title"),
                field(Some(lot), "received"),
                lot.id.clone(),
            )
        });
        let mut issues = rows(&self.query_quality(LOT_ISSUE_TYPE, None, None)?);
        issues.sort_by_key(|issue| (field(Some(issue), "date"), issue.id.clone()));
        // A picked issue shows the lot it was taken from.
        let of_issue = select.and_then(|id| {
            issues
                .iter()
                .find(|issue| issue.id == id)
                .map(|issue| field(Some(issue), "lot"))
        });
        let select = of_issue.as_deref().or(select);
        if let Some(id) = select {
            if !lots.iter().any(|lot| lot.id == id) {
                return Err(format!("{id} is not a lot"));
            }
        }
        let in_stock = |lot: &Row| lot.number("remaining").unwrap_or(0.0) > 0.0;
        // No clock is read: "now" is the day of the latest receipt or issue.
        let latest = lots
            .iter()
            .map(|lot| field(Some(lot), "received"))
            .chain(issues.iter().map(|issue| field(Some(issue), "date")))
            .max()
            .unwrap_or_default();
        let expired = |lot: &Row| lot.text("expires").is_some_and(|expires| expires < latest);
        let stock = lots.iter().filter(|lot| in_stock(lot)).collect::<Vec<_>>();
        let materials = stock
            .iter()
            .map(|lot| field(Some(lot), "title"))
            .collect::<BTreeSet<_>>();
        let deviations = issues
            .iter()
            .filter(|issue| issue.text("deviation").is_some())
            .collect::<Vec<_>>();
        let lot_name = |id: &str| {
            lots.iter().find(|lot| lot.id == id).map_or_else(
                || id.to_owned(),
                |lot| {
                    format!(
                        "{} lot {}",
                        field(Some(lot), "title"),
                        field(Some(lot), "lot")
                    )
                },
            )
        };
        let mut page = Page {
            id: "inventory".to_owned(),
            title: "Inventory".to_owned(),
            description:
                "Stock by lot, oldest first: the oldest lot of a material is issued first."
                    .to_owned(),
            actions: vec![
                action("Production", "page production"),
                action("Receive lot", "receive-lot"),
                action("Issue lot", "issue-lot"),
                action(crate::registers_model::CORRECT_LABEL, "set-record lot"),
            ],
            kpis: vec![
                kpi(
                    "Materials in stock",
                    materials.len(),
                    "with a lot left",
                    Tone::Blue,
                ),
                kpi("Lots in stock", stock.len(), "not used up", Tone::Blue),
                kpi(
                    "Units in stock",
                    count(
                        stock
                            .iter()
                            .map(|lot| lot.number("remaining").unwrap_or(0.0))
                            .sum::<f64>(),
                    ),
                    "left in all lots",
                    Tone::Blue,
                ),
                kpi(
                    "FIFO deviations",
                    deviations.len(),
                    "issued out of order",
                    if deviations.is_empty() {
                        Tone::Green
                    } else {
                        Tone::Orange
                    },
                ),
            ],
            charts: Vec::new(),
            tables: Vec::new(),
            detail: None,
            findings: Vec::new(),
        };
        let mut seen = BTreeSet::new();
        page.tables.push(table(
            "Stock, oldest first",
            &[
                "ID", "Material", "Lot", "Received", "Expires", "Left", "Of", "Location", "Issue",
            ],
            lots.iter()
                .map(|lot| {
                    let next =
                        in_stock(lot) && !expired(lot) && seen.insert(field(Some(lot), "title"));
                    TableRow {
                        id: lot.id.clone(),
                        cells: vec![
                            Cell::Link(lot.id.clone()),
                            Cell::text(field(Some(lot), "title")),
                            Cell::text(field(Some(lot), "lot")),
                            Cell::text(field(Some(lot), "received")),
                            Cell::text(field(Some(lot), "expires")),
                            Cell::text(count(lot.number("remaining").unwrap_or(0.0))),
                            Cell::text(count(lot.number("quantity").unwrap_or(0.0))),
                            Cell::text(field(Some(lot), "location")),
                            if in_stock(lot) && expired(lot) {
                                Cell::Pill("expired".to_owned(), Tone::Red)
                            } else if next {
                                Cell::Pill("issue next".to_owned(), Tone::Green)
                            } else if in_stock(lot) {
                                Cell::text("after the older".to_owned())
                            } else {
                                Cell::Pill("used up".to_owned(), Tone::Blue)
                            },
                        ],
                    }
                })
                .collect(),
        ));
        if !issues.is_empty() {
            page.tables.push(table(
                "Issues",
                &[
                    "ID",
                    "Date",
                    "Lot",
                    "Quantity",
                    "Production order",
                    "Deviation",
                ],
                issues
                    .iter()
                    .map(|issue| TableRow {
                        id: issue.id.clone(),
                        cells: vec![
                            Cell::Link(issue.id.clone()),
                            Cell::text(field(Some(issue), "date")),
                            Cell::text(lot_name(&field(Some(issue), "lot"))),
                            Cell::text(count(issue.number("quantity").unwrap_or(0.0))),
                            Cell::text(field(Some(issue), "order")),
                            Cell::text(field(Some(issue), "deviation")),
                        ],
                    })
                    .collect(),
            ));
        }
        // Traceability: the lot, the production orders it went into, the claims on those orders.
        let claims = rows(&self.query_quality(CLAIM_TYPE, None, None)?);
        let trace = lots
            .iter()
            .filter_map(|lot| {
                let orders = issues
                    .iter()
                    .filter(|issue| issue.text("lot").as_deref() == Some(lot.id.as_str()))
                    .filter_map(|issue| issue.text("order"))
                    .collect::<BTreeSet<_>>();
                if orders.is_empty() {
                    return None;
                }
                let hit = claims
                    .iter()
                    .filter(|claim| {
                        claim
                            .text("order")
                            .is_some_and(|order| orders.contains(&order))
                    })
                    .map(|claim| claim.id.clone())
                    .collect::<Vec<_>>();
                Some(TableRow {
                    id: lot.id.clone(),
                    cells: vec![
                        Cell::Link(lot.id.clone()),
                        Cell::text(lot_name(&lot.id)),
                        Cell::text(orders.iter().cloned().collect::<Vec<_>>().join(", ")),
                        if hit.is_empty() {
                            Cell::text("none".to_owned())
                        } else {
                            Cell::Pill(hit.join(", "), Tone::Red)
                        },
                    ],
                })
            })
            .collect::<Vec<_>>();
        if !trace.is_empty() {
            page.tables.push(table(
                "Traceability: lot, production orders, claims",
                &[
                    "ID",
                    "Lot",
                    "Went into production orders",
                    "Claims on those orders",
                ],
                trace,
            ));
        }
        let past = lots
            .iter()
            .filter(|lot| in_stock(lot) && expired(lot))
            .map(|lot| {
                format!(
                    "{}, expired {}",
                    lot_name(&lot.id),
                    field(Some(lot), "expires")
                )
            })
            .collect::<Vec<_>>();
        if !past.is_empty() {
            page.findings.push(Finding {
                title: format!("in stock past the expiry, as of {latest}"),
                items: past,
            });
        }
        if lots.is_empty() {
            page.findings.push(Finding {
                title: "no lot yet: use Receive lot, or receive-lot".to_owned(),
                items: Vec::new(),
            });
        }
        Ok(page)
    }
}
