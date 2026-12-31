//! Pages `productlife` (PRS-000 Section 49.3: the named state of a product over its life) and
//! `stagegates` (Section 49.2: what the cost model said when a gate was passed, and what it
//! says now). Both are read from the records every time and store nothing.

use std::collections::BTreeSet;

use super::super::break_even::BreakEven;
use super::super::*;
use super::field;
use super::operations::table;
use crate::operations_model::{PRODUCTION_ORDER_TYPE, SALES_ORDER_TYPE};
use crate::view_model::{Cell, Finding, Page, TableRow, Tone};

const COSTS: [(&str, &str); 4] = [
    ("cost_development", "development and tooling"),
    ("cost_production", "production"),
    ("cost_support", "service and spare parts"),
    ("cost_end", "ending it"),
];

/// Names of products are matched as written, without regard to case and spaces around them.
fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

fn of_product<'a>(records: &'a [Row], product: &'a str) -> impl Iterator<Item = &'a Row> {
    records
        .iter()
        .filter(move |row| same(&field(Some(row), "product"), product))
}

fn open_orders(records: &[Row], product: &str, ended: &[&str]) -> usize {
    of_product(records, product)
        .filter(|row| !ended.contains(&field(Some(row), "status").as_str()))
        .count()
}

fn finding(page: &mut Page, title: &str, items: Vec<String>) {
    if !items.is_empty() {
        page.findings.push(Finding {
            title: title.to_owned(),
            items,
        });
    }
}

impl DemoApp {
    fn records_of(&mut self, type_name: &str) -> Result<Vec<Row>, String> {
        let mut all = rows(&self.query_quality(type_name, None, None)?);
        all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        Ok(all)
    }

    pub(super) fn page_product_life(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut page = self.page_register("productlife", select)?;
        let products = self.records_of("registry.product_life")?;
        let production = self.records_of(PRODUCTION_ORDER_TYPE)?;
        let sales = self.records_of(SALES_ORDER_TYPE)?;
        let service = self.records_of("registry.service_case")?;
        let claims: Vec<Row> = self
            .read_claims()?
            .into_iter()
            .map(|view| view.claim)
            .collect();

        let mut open = Vec::new();
        let mut costs = Vec::new();
        let (mut made, mut served, mut undated) = (Vec::new(), Vec::new(), Vec::new());
        for row in &products {
            let product = field(Some(row), "name");
            let state = field(Some(row), "status");
            let named = format!("{} {product} ({})", row.id, state.replace('_', " "));
            let making = open_orders(&production, &product, &["completed", "cancelled"]);
            let ordered = open_orders(&sales, &product, &["delivered", "cancelled"]);
            let cases = open_orders(&service, &product, &["closed"]);
            let service_cost: f64 = of_product(&service, &product)
                .filter_map(|case| case.number("cost"))
                .sum();
            if matches!(state.as_str(), "service_only" | "withdrawn") && making + ordered > 0 {
                made.push(format!(
                    "{named}: {making} open production orders, {ordered} open sales orders"
                ));
            }
            if state == "withdrawn" && cases > 0 {
                served.push(format!("{named}: {cases} open service cases"));
            }
            if state == "end_of_life_notice" && field(Some(row), "last_order").is_empty() {
                undated.push(format!("{named}: until when is an order taken?"));
            }
            if matches!(state.as_str(), "end_of_life_notice" | "service_only")
                && field(Some(row), "served_until").is_empty()
            {
                undated.push(format!("{named}: until when is it served?"));
            }
            open.push(TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(product.clone()),
                    Cell::pill(state.replace('_', " ")),
                    Cell::text(making.to_string()),
                    Cell::text(ordered.to_string()),
                    Cell::text(cases.to_string()),
                    Cell::text(of_product(&claims, &product).count().to_string()),
                    Cell::text(format!("{:.2}", service_cost + 0.0)),
                ],
            });
            let entered: Vec<f64> = COSTS
                .iter()
                .filter_map(|(name, _)| row.number(name))
                .collect();
            if entered.is_empty() {
                continue;
            }
            let missing: Vec<&str> = COSTS
                .iter()
                .filter(|(name, _)| row.number(name).is_none())
                .map(|(_, label)| *label)
                .collect();
            let mut cells = vec![Cell::Link(row.id.clone()), Cell::text(product)];
            cells.extend(COSTS.iter().map(|(name, _)| {
                Cell::text(
                    row.number(name)
                        .map_or(String::new(), |value| format!("{value:.2}")),
                )
            }));
            cells.push(Cell::text(format!("{:.2}", entered.iter().sum::<f64>())));
            cells.push(Cell::text(missing.join(", ")));
            cells.push(Cell::text(field(Some(row), "basis")));
            costs.push(TableRow {
                id: row.id.clone(),
                cells,
            });
        }

        // A state is said, not guessed: what is made, sold or complained about without one.
        let mut unstated = BTreeSet::new();
        for row in production
            .iter()
            .chain(&sales)
            .chain(&service)
            .chain(&claims)
        {
            let product = field(Some(row), "product");
            if !product.trim().is_empty()
                && !products
                    .iter()
                    .any(|known| same(&field(Some(known), "name"), &product))
            {
                unstated.insert(product.trim().to_owned());
            }
        }

        if !open.is_empty() {
            page.tables.push(table(
                "What is still open for each product",
                &[
                    "ID",
                    "Product",
                    "State",
                    "Open production orders",
                    "Open sales orders",
                    "Open service cases",
                    "Claims",
                    "Service cost on record",
                ],
                open,
            ));
        }
        if !costs.is_empty() {
            page.tables.push(table(
                "Cost over the life",
                &[
                    "ID",
                    "Product",
                    "Development and tooling",
                    "Production",
                    "Service and spare parts",
                    "Ending it",
                    "Sum of what is entered",
                    "Not entered",
                    "Basis",
                ],
                costs,
            ));
            finding(
                &mut page,
                "How the cost over the life is counted",
                vec!["It is the sum of the figures entered, each an estimate with the basis written beside it. It is not a life cycle costing to a standard.".to_owned()],
            );
        }
        finding(&mut page, "Still made or ordered after it was left", made);
        finding(&mut page, "Withdrawn with service still open", served);
        finding(&mut page, "A date is not said", undated);
        finding(
            &mut page,
            "Products in orders, service cases or claims with no lifecycle state",
            unstated.into_iter().collect(),
        );
        Ok(page)
    }

    pub(super) fn page_stage_gates(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut page = self.page_register("stagegates", select)?;
        // The kept figures are shown beside those of today, in a table of their own.
        if let Some(list) = page.tables.first_mut() {
            if let Some(at) = list
                .columns
                .iter()
                .position(|column| column == "Break-even at the gate")
            {
                list.columns.remove(at);
                for row in &mut list.rows {
                    row.cells.remove(at);
                }
            }
        }
        let gates = self.records_of("registry.gate_review")?;
        let models = self.records_of("registry.cost_model")?;
        let mut shown = Vec::new();
        let (mut without, mut moved, mut against) = (Vec::new(), Vec::new(), Vec::new());
        for row in &gates {
            let product = field(Some(row), "name");
            let gate = field(Some(row), "gate");
            let result = field(Some(row), "result");
            let kept = field(Some(row), "at_gate");
            let model = field(Some(row), "costmodel");
            let now = models
                .iter()
                .find(|known| known.id == model)
                .map(|known| BreakEven::of(known).line())
                .unwrap_or_default();
            let named = format!("{} {product}, {gate} gate", row.id);
            let passed = result != "no_go";
            let since = if kept.is_empty() {
                if passed {
                    without.push(named.clone());
                }
                ("no estimate", Tone::Blue)
            } else if kept == now {
                ("unchanged", Tone::Green)
            } else {
                moved.push(format!("{named}: now {now}"));
                ("moved", Tone::Orange)
            };
            // The state stands before the basis, which is free text.
            let figures = kept.split(" (").next().unwrap_or_default();
            if passed && (figures.ends_with(": never") || figures.ends_with(": short of it")) {
                against.push(format!("{named}: {figures}"));
            }
            let decision = match result.as_str() {
                "go" => Tone::Green,
                "no_go" => Tone::Red,
                _ => Tone::Orange,
            };
            // What is looked for comes first: the figures are long and run off to the right.
            shown.push(TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(product),
                    Cell::text(gate),
                    Cell::Pill(result.replace('_', " "), decision),
                    Cell::Pill(since.0.to_owned(), since.1),
                    Cell::text(field(Some(row), "date")),
                    Cell::text(kept),
                    Cell::text(now),
                ],
            });
        }
        if !shown.is_empty() {
            page.tables.push(table(
                "Break-even at the gate and now",
                &[
                    "ID",
                    "Product",
                    "Gate",
                    "Decision",
                    "Since then",
                    "Date",
                    "At the gate",
                    "Now",
                ],
                shown,
            ));
        }
        finding(&mut page, "Passed without a break-even estimate", without);
        finding(
            &mut page,
            "Passed although the estimate did not pay off",
            against,
        );
        finding(
            &mut page,
            "The estimate has moved since the decision",
            moved,
        );
        Ok(page)
    }
}
