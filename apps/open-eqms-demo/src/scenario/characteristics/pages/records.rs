//! The pages of the records that pass from one department to the next: inspection results,
//! calibration, deliveries and the management review.

use super::super::*;
use super::operations::{action, count, kpi, table};
use super::{field, rows};
use crate::operations_model::{CUSTOMER_TYPE, SALES_ORDER_TYPE};
use crate::records_model::{
    CALIBRATION_TYPE, DELIVERY_TYPE, RECEIVING_TYPE, REVIEW_TYPE, SAMPLE_CHECK_TYPE,
};
use crate::view_model::{Cell, Finding, Page, TableRow, Tone};

fn verdict(result: &str) -> Cell {
    Cell::Pill(
        result.replace('_', " "),
        match result {
            "pass" | "accepted" => Tone::Green,
            "adjusted" | "accepted_with_deviation" => Tone::Orange,
            _ => Tone::Red,
        },
    )
}

fn page(id: &str, title: &str, description: &str, actions: Vec<(&str, &str)>) -> Page {
    Page {
        id: id.to_owned(),
        title: title.to_owned(),
        description: description.to_owned(),
        actions: actions
            .into_iter()
            .map(|(label, command)| action(label, command))
            .collect(),
        kpis: Vec::new(),
        charts: Vec::new(),
        tables: Vec::new(),
        detail: None,
        findings: Vec::new(),
    }
}

fn sorted(mut found: Vec<Row>, key: &str) -> Vec<Row> {
    found.sort_by_key(|row| (field(Some(row), key), row.id.clone()));
    found
}

fn check(row: &Row, id: &str) -> bool {
    row.id == id
}

impl DemoApp {
    /// Receiving inspections and checks of samples: what was found, and whether it passed.
    pub(super) fn page_test_results(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let receiving = sorted(
            rows(&self.query_quality(RECEIVING_TYPE, None, None)?),
            "date",
        );
        let samples = sorted(
            rows(&self.query_quality(SAMPLE_CHECK_TYPE, None, None)?),
            "date",
        );
        if let Some(id) = select {
            if !receiving.iter().chain(&samples).any(|row| check(row, id)) {
                return Err(format!("{id} is not an inspection or a check"));
            }
        }
        let rejected = receiving
            .iter()
            .filter(|row| row.text("result").as_deref() == Some("rejected"))
            .count();
        let failed = samples
            .iter()
            .filter(|row| row.text("result").as_deref() == Some("fail"))
            .count();
        let mut page = page(
            "testresults",
            "Test results & deviations",
            "Receiving inspection of what was delivered and visual and measured checks of samples.",
            vec![
                ("Receiving inspection", "add-receiving-inspection"),
                ("Check a sample", "add-sample-check"),
            ],
        );
        page.kpis = vec![
            kpi(
                "Receiving inspections",
                receiving.len(),
                "recorded",
                Tone::Blue,
            ),
            kpi(
                "Deliveries rejected",
                rejected,
                "not accepted",
                if rejected > 0 { Tone::Red } else { Tone::Green },
            ),
            kpi(
                "Sample checks",
                samples.len(),
                "visual and measured",
                Tone::Blue,
            ),
            kpi(
                "Checks failed",
                failed,
                "outside the limits or judged bad",
                if failed > 0 { Tone::Red } else { Tone::Green },
            ),
        ];
        page.tables.push(table(
            "Receiving inspection",
            &[
                "ID",
                "Material",
                "Supplier",
                "Delivery note",
                "Date",
                "Delivered",
                "Checked",
                "Result",
                "Findings",
                "Plan",
                "Defective",
            ],
            receiving
                .iter()
                .map(|row| TableRow {
                    id: row.id.clone(),
                    cells: vec![
                        Cell::Link(row.id.clone()),
                        Cell::text(field(Some(row), "title")),
                        Cell::text(field(Some(row), "supplier")),
                        Cell::text(field(Some(row), "delivery_note")),
                        Cell::text(field(Some(row), "date")),
                        Cell::text(count(row.number("delivered").unwrap_or(0.0))),
                        Cell::text(count(row.number("checked").unwrap_or(0.0))),
                        verdict(&field(Some(row), "result")),
                        Cell::text(field(Some(row), "findings")),
                        Cell::text(field(Some(row), "plan")),
                        Cell::text(row.number("defective").map(count).unwrap_or_default()),
                    ],
                })
                .collect(),
        ));
        let number = |row: &Row, name: &str| {
            row.number(name)
                .map_or_else(String::new, |value| format!("{value}"))
        };
        page.tables.push(table(
            "Checks of samples",
            &[
                "ID",
                "Characteristic",
                "Kind",
                "Of",
                "Sample",
                "Date",
                "Limits",
                "Measured",
                "Result",
            ],
            samples
                .iter()
                .map(|row| TableRow {
                    id: row.id.clone(),
                    cells: vec![
                        Cell::Link(row.id.clone()),
                        Cell::text(field(Some(row), "title")),
                        Cell::text(field(Some(row), "kind")),
                        Cell::text(field(Some(row), "subject")),
                        Cell::text(field(Some(row), "sample")),
                        Cell::text(field(Some(row), "date")),
                        Cell::text(match (row.number("lower"), row.number("upper")) {
                            (None, None) => String::new(),
                            _ => format!(
                                "{} .. {} {}",
                                number(row, "lower"),
                                number(row, "upper"),
                                field(Some(row), "unit")
                            ),
                        }),
                        Cell::text(number(row, "measured")),
                        verdict(&field(Some(row), "result")),
                    ],
                })
                .collect(),
        ));
        for row in receiving
            .iter()
            .filter(|row| row.text("result").as_deref() == Some("rejected"))
        {
            page.findings.push(Finding {
                title: format!(
                    "{} of {} from {} was rejected",
                    row.id,
                    field(Some(row), "title"),
                    field(Some(row), "supplier")
                ),
                items: vec![field(Some(row), "findings")],
            });
        }
        if !receiving.is_empty() || !samples.is_empty() {
            page.actions.push(super::operations::action(
                crate::registers_model::CORRECT_LABEL,
                "set-record receiving",
            ));
        }
        Ok(page)
    }

    pub(super) fn page_calibration(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let all = rows(&self.query_quality(CALIBRATION_TYPE, None, None)?);
        if let Some(id) = select {
            if !all.iter().any(|row| check(row, id)) {
                return Err(format!("{id} is not a calibration"));
            }
        }
        // The latest calibration of each equipment says when the next one is due.
        let mut latest = BTreeMap::<String, Row>::new();
        for row in sorted(all.clone(), "date") {
            latest.insert(field(Some(&row), "title"), row);
        }
        let failed = latest
            .values()
            .filter(|row| row.text("result").as_deref() == Some("fail"))
            .count();
        let mut page = page(
            "calibration",
            "Calibration & measurement systems",
            "The calibration of the measuring equipment and when the next one is due.",
            vec![("Calibration", "add-calibration"), ("MSA", "page msa")],
        );
        page.kpis = vec![
            kpi("Equipment", latest.len(), "with a calibration", Tone::Blue),
            kpi("Calibrations", all.len(), "recorded", Tone::Blue),
            kpi(
                "Failed at last calibration",
                failed,
                "not fit for use",
                if failed > 0 { Tone::Red } else { Tone::Green },
            ),
        ];
        let mut due = latest.values().cloned().collect::<Vec<_>>();
        due.sort_by_key(|row| (field(Some(row), "next_due"), row.id.clone()));
        page.tables.push(table(
            "Next due, soonest first",
            &[
                "ID",
                "Equipment",
                "Last calibrated",
                "Next due",
                "Result",
                "Standard",
                "Performed by",
                "Certificate",
            ],
            due.iter()
                .map(|row| TableRow {
                    id: row.id.clone(),
                    cells: vec![
                        Cell::Link(row.id.clone()),
                        Cell::text(field(Some(row), "title")),
                        Cell::text(field(Some(row), "date")),
                        Cell::text(field(Some(row), "next_due")),
                        verdict(&field(Some(row), "result")),
                        Cell::text(field(Some(row), "standard")),
                        Cell::text(field(Some(row), "performed_by")),
                        Cell::text(field(Some(row), "certificate")),
                    ],
                })
                .collect(),
        ));
        if all.is_empty() {
            page.findings.push(Finding {
                title: "no calibration yet: use Calibration, or add-calibration".to_owned(),
                items: Vec::new(),
            });
        }
        if !all.is_empty() {
            page.actions.push(super::operations::action(
                crate::registers_model::CORRECT_LABEL,
                "set-record calibration",
            ));
        }
        Ok(page)
    }

    pub(super) fn page_delivery(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let deliveries = sorted(
            rows(&self.query_quality(DELIVERY_TYPE, None, None)?),
            "date",
        );
        let orders = rows(&self.query_quality(SALES_ORDER_TYPE, None, None)?);
        let customers = rows(&self.query_quality(CUSTOMER_TYPE, None, None)?);
        if let Some(id) = select {
            if !deliveries.iter().any(|row| check(row, id)) {
                return Err(format!("{id} is not a delivery"));
            }
        }
        let mut page = page(
            "delivery",
            "Delivery evidence & transport deviations",
            "The deliveries to the customers, by delivery note, and what is still to be delivered.",
            vec![
                ("New delivery", "add-delivery"),
                ("Customers", "page customers"),
            ],
        );
        let open = orders
            .iter()
            .filter(|order| {
                matches!(
                    order.text("status").as_deref(),
                    Some("open" | "in_production")
                )
            })
            .count();
        page.kpis = vec![
            kpi("Deliveries", deliveries.len(), "delivery notes", Tone::Blue),
            kpi(
                "Pieces delivered",
                count(
                    deliveries
                        .iter()
                        .map(|row| row.number("quantity").unwrap_or(0.0))
                        .sum::<f64>(),
                ),
                "in all",
                Tone::Green,
            ),
            kpi(
                "Orders still open",
                open,
                "to be delivered",
                if open > 0 { Tone::Orange } else { Tone::Green },
            ),
        ];
        let customer_of = |order_id: &str| {
            orders
                .iter()
                .find(|order| order.id == order_id)
                .map(|order| {
                    let id = field(Some(order), "customer");
                    let name = customers
                        .iter()
                        .find(|customer| customer.id == id)
                        .map(|customer| field(Some(customer), "title"))
                        .unwrap_or(id);
                    format!("{} {}", name, field(Some(order), "title"))
                })
                .unwrap_or_default()
        };
        page.tables.push(table(
            "Delivery notes",
            &[
                "ID",
                "Delivery note",
                "Date",
                "Customer and order",
                "Pieces",
                "Carrier",
            ],
            deliveries
                .iter()
                .map(|row| TableRow {
                    id: row.id.clone(),
                    cells: vec![
                        Cell::Link(row.id.clone()),
                        Cell::text(field(Some(row), "title")),
                        Cell::text(field(Some(row), "date")),
                        Cell::text(customer_of(&field(Some(row), "sales_order"))),
                        Cell::text(count(row.number("quantity").unwrap_or(0.0))),
                        Cell::text(field(Some(row), "carrier")),
                    ],
                })
                .collect(),
        ));
        if !deliveries.is_empty() {
            page.actions.push(super::operations::action(
                crate::registers_model::CORRECT_LABEL,
                "set-record delivery",
            ));
        }
        Ok(page)
    }

    pub(super) fn page_management_review(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let reviews = sorted(rows(&self.query_quality(REVIEW_TYPE, None, None)?), "date");
        if let Some(id) = select {
            if !reviews.iter().any(|row| check(row, id)) {
                return Err(format!("{id} is not a management review"));
            }
        }
        let mut page = page(
            "managementreview",
            "Management review",
            "The reviews of the management: what was looked at, what was decided and what follows.",
            vec![
                ("Management review", "add-management-review"),
                ("PESTEL", "page pestel"),
                ("SWOT", "page swot"),
            ],
        );
        page.kpis = vec![
            kpi("Reviews", reviews.len(), "held", Tone::Blue),
            kpi(
                "Last review",
                reviews
                    .last()
                    .map_or_else(|| "-".to_owned(), |row| field(Some(row), "date")),
                "date",
                Tone::Blue,
            ),
            kpi(
                "Next review",
                reviews
                    .iter()
                    .filter_map(|row| row.text("next"))
                    .max()
                    .unwrap_or_else(|| "-".to_owned()),
                "planned",
                Tone::Orange,
            ),
        ];
        page.tables.push(table(
            "Reviews",
            &[
                "ID",
                "Review",
                "Date",
                "Attendees",
                "Inputs",
                "Decisions",
                "Actions",
                "Next",
            ],
            reviews
                .iter()
                .map(|row| TableRow {
                    id: row.id.clone(),
                    cells: vec![
                        Cell::Link(row.id.clone()),
                        Cell::text(field(Some(row), "title")),
                        Cell::text(field(Some(row), "date")),
                        Cell::text(field(Some(row), "attendees")),
                        Cell::text(field(Some(row), "inputs")),
                        Cell::text(field(Some(row), "decisions")),
                        Cell::text(field(Some(row), "actions")),
                        Cell::text(field(Some(row), "next")),
                    ],
                })
                .collect(),
        ));
        if !reviews.is_empty() {
            page.actions.push(super::operations::action(
                crate::registers_model::CORRECT_LABEL,
                "set-record management-review",
            ));
        }
        Ok(page)
    }
}
