//! The customers with their codes and the orders they placed.

use super::super::*;
use super::operations::{action, count, kpi, reason_words, table};
use super::{field, rows};
use crate::operations_model::{CUSTOMER_TYPE, SALES_ORDER_TYPE};
use crate::view_model::{Cell, Finding, Page, TableRow, Tone};

impl DemoApp {
    pub(super) fn page_customers(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut customers = rows(&self.query_quality(CUSTOMER_TYPE, None, None)?);
        customers.sort_by_key(|customer| (field(Some(customer), "code"), customer.id.clone()));
        let mut orders = rows(&self.query_quality(SALES_ORDER_TYPE, None, None)?);
        orders.sort_by_key(|order| (field(Some(order), "delivery"), order.id.clone()));
        if let Some(id) = select {
            if !customers.iter().chain(&orders).any(|row| row.id == id) {
                return Err(format!("{id} is not a customer or an order of one"));
            }
        }
        let claims = self.read_claims().unwrap_or_default();
        let is_open = |order: &Row| {
            matches!(
                order.text("status").as_deref(),
                Some("open" | "in_production")
            )
        };
        let open_pieces = orders
            .iter()
            .filter(|order| is_open(order))
            .map(|order| order.number("quantity").unwrap_or(0.0))
            .sum::<f64>();
        let unmade = orders
            .iter()
            .filter(|order| is_open(order) && order.text("order").is_none())
            .count();
        let name_of = |id: &str| {
            customers
                .iter()
                .find(|customer| customer.id == id)
                .map_or_else(
                    || id.to_owned(),
                    |customer| {
                        format!(
                            "{} {}",
                            field(Some(customer), "code"),
                            field(Some(customer), "title")
                        )
                    },
                )
        };
        let mut page = Page {
            id: "customers".to_owned(),
            title: "Customers".to_owned(),
            description: "The customers with their codes and the orders they placed.".to_owned(),
            actions: vec![
                action("Production", "page production"),
                action("Claims", "page claims"),
                action("New customer", "add-customer"),
                action("New sales order", "add-sales-order"),
                action(crate::registers_model::CORRECT_LABEL, "set-record customer"),
                action("Sales order status", "set-sales-order-status"),
            ],
            kpis: vec![
                kpi("Customers", customers.len(), "with a code", Tone::Blue),
                kpi(
                    "Open orders",
                    orders.iter().filter(|order| is_open(order)).count(),
                    "to be delivered",
                    Tone::Orange,
                ),
                kpi(
                    "Pieces to deliver",
                    count(open_pieces),
                    "on open orders",
                    Tone::Blue,
                ),
                kpi(
                    "No production order",
                    unmade,
                    "open orders nobody makes yet",
                    if unmade > 0 { Tone::Red } else { Tone::Green },
                ),
            ],
            charts: Vec::new(),
            tables: vec![
                table(
                    "Customers",
                    &[
                        "ID",
                        "Code",
                        "Customer",
                        "Country",
                        "Contact",
                        "Open orders",
                        "Claims",
                    ],
                    customers
                        .iter()
                        .map(|customer| TableRow {
                            id: customer.id.clone(),
                            cells: vec![
                                Cell::Link(customer.id.clone()),
                                Cell::text(field(Some(customer), "code")),
                                Cell::text(field(Some(customer), "title")),
                                Cell::text(field(Some(customer), "country")),
                                Cell::text(field(Some(customer), "contact")),
                                Cell::text(
                                    orders
                                        .iter()
                                        .filter(|order| {
                                            is_open(order)
                                                && order.text("customer").as_deref()
                                                    == Some(customer.id.as_str())
                                        })
                                        .count()
                                        .to_string(),
                                ),
                                Cell::text(
                                    claims
                                        .iter()
                                        .filter(|view| {
                                            view.claim.text("customer") == customer.text("title")
                                        })
                                        .count()
                                        .to_string(),
                                ),
                            ],
                        })
                        .collect(),
                ),
                table(
                    "Orders of the customers",
                    &[
                        "ID",
                        "Order",
                        "Customer",
                        "Ordered",
                        "Product",
                        "Pieces",
                        "Delivery",
                        "Production order",
                        "Status",
                    ],
                    orders
                        .iter()
                        .map(|order| TableRow {
                            id: order.id.clone(),
                            cells: vec![
                                Cell::Link(order.id.clone()),
                                Cell::text(field(Some(order), "title")),
                                Cell::text(name_of(&field(Some(order), "customer"))),
                                Cell::text(field(Some(order), "date")),
                                Cell::text(
                                    format!(
                                        "{} {}",
                                        field(Some(order), "product_code"),
                                        field(Some(order), "product")
                                    )
                                    .trim(),
                                ),
                                Cell::text(count(order.number("quantity").unwrap_or(0.0))),
                                Cell::text(field(Some(order), "delivery")),
                                Cell::text(order.text("order").unwrap_or_else(|| "-".to_owned())),
                                Cell::Pill(
                                    reason_words(&field(Some(order), "status")),
                                    match field(Some(order), "status").as_str() {
                                        "delivered" => Tone::Green,
                                        "in_production" => Tone::Orange,
                                        "cancelled" => Tone::Blue,
                                        _ => Tone::Red,
                                    },
                                ),
                            ],
                        })
                        .collect(),
                ),
            ],
            detail: None,
            findings: Vec::new(),
        };
        if customers.is_empty() {
            page.findings.push(Finding {
                title: "no customer yet: use New customer, or add-customer".to_owned(),
                items: Vec::new(),
            });
        }
        Ok(page)
    }
}
