//! Transport and cold chain (PRS-000 Section 40.6), on the page of the conditions measured on
//! the way: what the readings of each shipment show, whether an excursion has been decided, and
//! whether its packaging and route were validated. Nothing is stored; what happens to the goods
//! is decided by a person and written on the page of excursion assessments.

use super::super::*;
use super::field;
use super::operations::table;
use crate::view_model::{Cell, Finding, Page, TableRow, Tone};

fn folded(said: &str) -> String {
    said.trim().to_lowercase()
}

/// Whether a reading is outside its own allowed range.
fn outside(reading: &Row) -> bool {
    reading.number("measured").is_some_and(|measured| {
        reading
            .number("lower")
            .is_some_and(|lower| measured < lower)
            || reading
                .number("upper")
                .is_some_and(|upper| measured > upper)
    })
}

/// The latest decided validation of this kind for what is named; records come in entry order.
fn latest<'a>(validations: &'a [Row], kind: &str, name: &str) -> Option<&'a Row> {
    let mut decided: Vec<&Row> = validations
        .iter()
        .filter(|row| {
            field(Some(row), "kind") == kind
                && folded(&field(Some(row), "name")) == folded(name)
                && matches!(field(Some(row), "outcome").as_str(), "passed" | "failed")
        })
        .collect();
    // Stable: of one day the order of entry stays.
    decided.sort_by_key(|row| field(Some(row), "date"));
    decided.last().copied()
}

/// What is wrong with the validation of the packaging or route of a shipment, if anything.
fn lacking(
    validations: &[Row],
    kind: &str,
    what: &str,
    name: &str,
    hours: Option<f64>,
    today: &str,
) -> Option<String> {
    let Some(found) = latest(validations, kind, name) else {
        return Some(format!("{what} not validated"));
    };
    if field(Some(found), "outcome") == "failed" {
        return Some(format!("{what} validation failed"));
    }
    let next = field(Some(found), "next");
    if !next.is_empty() && next.as_str() < today {
        return Some(format!("{what} validation out of date"));
    }
    match (hours, found.number("hours")) {
        (Some(taken), Some(covered)) if taken > covered => Some(format!(
            "longer than the {what} is validated for ({covered} h)"
        )),
        _ => None,
    }
}

impl DemoApp {
    pub(super) fn page_transport_conditions(
        &mut self,
        select: Option<&str>,
    ) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut page = self.page_register("coldchain", select)?;
        let ordered = |type_name: &str, app: &mut Self| -> Result<Vec<Row>, String> {
            let mut found = rows(&app.query_quality(type_name, None, None)?);
            found.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
            Ok(found)
        };
        let shipments = ordered("registry.shipment", self)?;
        if shipments.is_empty() {
            return Ok(page);
        }
        let readings = ordered("registry.transport_condition", self)?;
        let validations = ordered("registry.transport_validation", self)?;
        let assessments = ordered("registry.excursion_assessment", self)?;
        let today = self.today();

        let mut judged = Vec::new();
        let (mut undecided, mut unexplained, mut unread) = (Vec::new(), Vec::new(), Vec::new());
        for shipment in &shipments {
            let name = field(Some(shipment), "name");
            let status = field(Some(shipment), "status");
            let mine: Vec<&Row> = readings
                .iter()
                .filter(|row| field(Some(row), "shipment") == shipment.id)
                .collect();
            let Some(first) = mine.first() else {
                if matches!(status.as_str(), "delivered" | "problem") {
                    unread.push(name);
                }
                continue;
            };
            let measured: Vec<f64> = mine
                .iter()
                .filter_map(|row| row.number("measured"))
                .collect();
            let lowest = measured.iter().copied().fold(f64::INFINITY, f64::min);
            let highest = measured.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let out: Vec<&&Row> = mine.iter().filter(|row| outside(row)).collect();
            let hours = mine
                .iter()
                .filter_map(|row| row.number("hours"))
                .fold(None, |most: Option<f64>, value| {
                    Some(most.map_or(value, |most| most.max(value)))
                });

            // The latest assessment of the shipment, by its date and then the order of entry.
            let mut of_it: Vec<&Row> = assessments
                .iter()
                .filter(|row| field(Some(row), "shipment") == shipment.id)
                .collect();
            of_it.sort_by_key(|row| field(Some(row), "date"));
            let decision = of_it
                .last()
                .map(|row| field(Some(row), "decision"))
                .unwrap_or_default();
            if let Some(row) = of_it.last() {
                if decision == "release"
                    && (field(Some(row), "reason").is_empty() || field(Some(row), "by").is_empty())
                {
                    unexplained.push(name.clone());
                }
            }
            let state = if out.is_empty() {
                Cell::Pill("within limits".to_owned(), Tone::Green)
            } else {
                match decision.as_str() {
                    "release" => Cell::Pill("excursion, released".to_owned(), Tone::Blue),
                    "reject" => Cell::Pill("excursion, rejected".to_owned(), Tone::Orange),
                    "return" => Cell::Pill("excursion, returned".to_owned(), Tone::Orange),
                    _ => {
                        undecided.push(format!(
                            "{name}: {} of {} readings outside",
                            out.len(),
                            mine.len()
                        ));
                        Cell::Pill("excursion: decide".to_owned(), Tone::Red)
                    }
                }
            };

            let mut lacks = Vec::new();
            for (kind, what, said) in [
                ("packaging_qualification", "packaging", "packaging"),
                ("route_risk", "route", "route"),
            ] {
                let named = field(Some(shipment), said);
                if !named.trim().is_empty() {
                    lacks.extend(lacking(&validations, kind, what, &named, hours, &today));
                }
            }

            // Selecting the line shows the first reading outside, or else the first one.
            let shown = out.first().map_or(first.id.clone(), |row| row.id.clone());
            judged.push(TableRow {
                id: shown,
                cells: vec![
                    Cell::text(&name),
                    state,
                    Cell::text(mine.len().to_string()),
                    Cell::text(out.len().to_string()),
                    Cell::text(lowest.to_string()),
                    Cell::text(highest.to_string()),
                    Cell::text(hours.map(|hours| hours.to_string()).unwrap_or_default()),
                    Cell::text(lacks.join("; ")),
                ],
            });
        }
        if !judged.is_empty() {
            page.tables.push(table(
                "Each shipment",
                &[
                    "Shipment",
                    "State",
                    "Readings",
                    "Outside",
                    "Lowest",
                    "Highest",
                    "Hours",
                    "Packaging and route",
                ],
                judged,
            ));
        }
        for (title, items) in [
            ("Excursion with no decision on the goods", undecided),
            ("Released without a reason or who decided", unexplained),
            ("Delivered with no reading", unread),
        ] {
            if !items.is_empty() {
                page.findings.push(Finding {
                    title: title.to_owned(),
                    items,
                });
            }
        }
        page.findings.push(Finding {
            title: "How it is read".to_owned(),
            items: vec![
                "A reading is outside when it is beyond its own lowest or highest allowed value. How long it stayed there is not worked out from the readings.".to_owned(),
                "Packaging and route are looked up by the name the shipment gives, among the passed and failed records on Transport validation; the latest counts. A shipment that names neither is not checked.".to_owned(),
                "What happens to the goods is the latest record on Excursion assessments. The program does not decide it.".to_owned(),
            ],
        });
        Ok(page)
    }
}
