//! Customer needs, the design verification plan, value analysis and standard material
//! profiles with their cutting (PRS-000 Sections 42.5, 43.1 and 43.2). Worked out from the
//! records every time.

use super::super::*;
use super::method_sheets::{finding, grouped, text};
use super::operations::table;
use crate::method_sheets_model::{cut, value_index};
use crate::view_model::{Cell, Page, TableRow};

/// More pieces than this are not laid out: the figure would not be read.
const MOST_PIECES: f64 = 10_000.0;

fn voc_sheet(all: &[Row], page: &mut Page) {
    if all.is_empty() {
        return;
    }
    let importance = |row: &Row| row.number("importance").unwrap_or(0.0);
    let mut ordered: Vec<&Row> = all.iter().collect();
    ordered.sort_by(|a, b| importance(b).total_cmp(&importance(a)));
    page.tables.push(table(
        "Needs by importance",
        &[
            "ID",
            "Product",
            "Need",
            "Importance",
            "Requirement",
            "Measure",
        ],
        ordered
            .iter()
            .map(|row| TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(text(row, "product")),
                    Cell::text(text(row, "name")),
                    Cell::text(importance(row).to_string()),
                    Cell::text(text(row, "requirement")),
                    Cell::text(text(row, "measure")),
                ],
            })
            .collect(),
    ));
    let without = |name: &str| {
        ordered
            .iter()
            .filter(|row| text(row, name).is_empty())
            .map(|row| format!("{} {}", row.id, text(row, "name")))
            .collect::<Vec<_>>()
    };
    finding(
        page,
        "needs not yet turned into a requirement",
        without("requirement"),
    );
    finding(
        page,
        "needs with no way of measuring them",
        without("measure"),
    );
}

fn dvp_sheet(all: &[Row], page: &mut Page) {
    if all.is_empty() {
        return;
    }
    let rows = grouped(all, |row| text(row, "product"))
        .into_iter()
        .map(|(product, tests)| {
            let count = |status: &str| {
                tests
                    .iter()
                    .filter(|row| text(row, "status") == status)
                    .count()
                    .to_string()
            };
            TableRow {
                id: tests[0].id.clone(),
                cells: vec![
                    Cell::Link(tests[0].id.clone()),
                    Cell::text(product),
                    Cell::text(tests.len().to_string()),
                    Cell::text(count("planned")),
                    Cell::text(count("running")),
                    Cell::text(count("passed")),
                    Cell::text(count("failed")),
                ],
            }
        })
        .collect();
    page.tables.push(table(
        "Where the verification of each product stands",
        &[
            "ID", "Product", "Tests", "Planned", "Running", "Passed", "Failed",
        ],
        rows,
    ));
    let those = |test: &dyn Fn(&Row) -> bool| {
        all.iter()
            .filter(|row| test(row))
            .map(|row| format!("{} {}", row.id, text(row, "name")))
            .collect::<Vec<_>>()
    };
    let said = |row: &Row| matches!(text(row, "status").as_str(), "passed" | "failed");
    finding(
        page,
        "tests failed",
        those(&|row| text(row, "status") == "failed"),
    );
    finding(
        page,
        "results with no report or evidence named",
        those(&|row| said(row) && text(row, "report").is_empty()),
    );
    finding(
        page,
        "tests with no acceptance criterion",
        those(&|row| text(row, "status") != "cancelled" && text(row, "acceptance").is_empty()),
    );
}

fn value_sheet(all: &[Row], page: &mut Page) {
    if all.is_empty() {
        return;
    }
    let number = |row: &Row, name: &str| row.number(name).unwrap_or(0.0);
    let mut rows = Vec::new();
    let mut dear = Vec::new();
    for (product, functions) in grouped(all, |row| text(row, "product")) {
        let sum = |name: &str| functions.iter().map(|row| number(row, name)).sum::<f64>();
        let (importance_all, cost_all) = (sum("importance"), sum("cost"));
        let share = |value: f64, whole: f64| {
            if whole > 0.0 {
                format!("{:.0} %", 100.0 * value / whole)
            } else {
                "-".to_owned()
            }
        };
        for row in functions {
            let (importance, cost) = (number(row, "importance"), number(row, "cost"));
            let index = value_index(importance, importance_all, cost, cost_all);
            if index.is_some_and(|index| index < 1.0) {
                dear.push(format!(
                    "{product}: {} takes {} of the cost for {} of the importance",
                    text(row, "name"),
                    share(cost, cost_all),
                    share(importance, importance_all)
                ));
            }
            rows.push(TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(product.clone()),
                    Cell::text(text(row, "name")),
                    Cell::text(share(importance, importance_all)),
                    Cell::text(share(cost, cost_all)),
                    Cell::text(index.map_or_else(|| "-".to_owned(), |index| format!("{index:.2}"))),
                ],
            });
        }
    }
    page.tables.push(table(
        "Value of each function",
        &[
            "ID",
            "Product",
            "Function",
            "Share of importance",
            "Share of cost",
            "Value index",
        ],
        rows,
    ));
    finding(
        page,
        "functions that cost more than their share of importance",
        dear,
    );
}

/// Adds what the records of a design register say. `None` for any other register; otherwise
/// whether the usual chart of the register is still wanted.
pub(super) fn add(slug: &str, all: &[Row], page: &mut Page) -> Option<bool> {
    match slug {
        "customer-need" => voc_sheet(all, page),
        "dvp-item" => {
            dvp_sheet(all, page);
            return Some(true);
        }
        "value-function" => value_sheet(all, page),
        "standard-profile" => {
            let unsourced = all
                .iter()
                .filter(|row| row.number("price").is_some() && text(row, "source").is_empty())
                .map(|row| format!("{} {}", row.id, text(row, "name")))
                .collect();
            finding(page, "prices with no source and date", unsourced);
            return Some(true);
        }
        _ => return None,
    }
    Some(false)
}

impl DemoApp {
    /// What the pieces cut from each standard profile need: length, mass, bars and cost.
    pub(super) fn cutting(&mut self, uses: &[Row], page: &mut Page) -> Result<(), String> {
        if uses.is_empty() {
            return Ok(());
        }
        let profiles = rows(&self.query_quality("registry.standard_profile", None, None)?);
        let figure = |value: Option<f64>, digits: usize| {
            Cell::text(value.map_or_else(String::new, |value| format!("{value:.digits$}")))
        };
        let mut table_rows = Vec::new();
        let (mut long, mut no_length) = (Vec::new(), Vec::new());
        for (id, pieces) in grouped(uses, |row| text(row, "profile")) {
            let Some(profile) = profiles.iter().find(|row| row.id == id) else {
                continue;
            };
            let name = text(profile, "name");
            let many: f64 = pieces
                .iter()
                .map(|row| row.number("quantity").unwrap_or(1.0).round())
                .sum();
            let millimetres: f64 = pieces
                .iter()
                .map(|row| {
                    row.number("length").unwrap_or(0.0)
                        * row.number("quantity").unwrap_or(1.0).round()
                })
                .sum();
            let metres = millimetres / 1000.0;
            let stock = profile
                .number("stock_length")
                .filter(|length| *length > 0.0);
            let kerf = pieces
                .iter()
                .filter_map(|row| row.number("kerf"))
                .fold(0.0, f64::max);
            let laid = stock.filter(|_| many <= MOST_PIECES).and_then(|stock| {
                let lengths: Vec<f64> = pieces
                    .iter()
                    .flat_map(|row| {
                        let length = row.number("length").unwrap_or(0.0);
                        let many = row.number("quantity").unwrap_or(1.0).round() as usize;
                        std::iter::repeat_n(length, many)
                    })
                    .collect();
                cut(&lengths, stock, kerf)
            });
            if stock.is_none() {
                no_length.push(format!("{id} {name}"));
            }
            if let Some(laid) = laid.filter(|laid| laid.too_long > 0) {
                long.push(format!(
                    "{name}: {} pieces are longer than the stock length",
                    laid.too_long
                ));
            }
            let cost = laid
                .zip(stock)
                .zip(profile.number("price"))
                .map(|((laid, stock), price)| laid.bars as f64 * stock / 1000.0 * price);
            table_rows.push(TableRow {
                id: pieces[0].id.clone(),
                cells: vec![
                    Cell::Link(pieces[0].id.clone()),
                    Cell::text(format!("{id} {name}")),
                    Cell::text(format!("{many:.0}")),
                    figure(Some(metres), 2),
                    figure(profile.number("mass").map(|mass| mass * metres), 2),
                    Cell::text(laid.map_or_else(String::new, |laid| laid.bars.to_string())),
                    Cell::text(
                        laid.filter(|laid| laid.bars > 0)
                            .map_or_else(String::new, |laid| {
                                format!("{:.0} %", 100.0 * laid.offcut)
                            }),
                    ),
                    figure(cost, 2),
                ],
            });
        }
        page.tables.push(table(
            "What to buy of each profile",
            &[
                "ID",
                "Profile",
                "Pieces",
                "Length, m",
                "Mass, kg",
                "Stock lengths",
                "Offcut",
                "Cost of the lengths",
            ],
            table_rows,
        ));
        finding(page, "profiles with no stock length entered", no_length);
        finding(page, "pieces that cannot be cut", long);
        finding(
            page,
            "How the cutting is counted",
            vec![
                "Longest pieces first, each into the first stock length with room for it and its cut: a good layout, not a proven best one.".to_owned(),
            ],
        );
        Ok(())
    }
}
