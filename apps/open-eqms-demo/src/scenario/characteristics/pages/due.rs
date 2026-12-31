//! Page `duedates`: what is past its date and what comes in the next 30 days (PRS-000 Section
//! 19, reviews that are due). It reads the day of the machine, or the day asked for with
//! `page duedates 2026-12-31`, and writes nothing.

use std::collections::BTreeMap;

use super::super::*;
use super::field;
use super::operations::{kpi, table};
use crate::calendar::{days_from_civil, parts};
use crate::claims_model::{CLAIM_STEP_TYPE, STEPS};
use crate::fmea_model::ACTION_TYPE;
use crate::operations_model::{MAINTENANCE_TYPE, PRODUCTION_ORDER_TYPE, SALES_ORDER_TYPE};
use crate::records_model::{CALIBRATION_TYPE, REVIEW_TYPE};
use crate::registers_model::all_registers;
use crate::validation_model::{status_of, STAGES, VALIDATION_TEST_TYPE};
use crate::view_model::{Cell, DetailPanel, Finding, Page, TableRow, Tone};

/// How far ahead a date is told, in days.
const AHEAD: i64 = 30;

/// Statuses of a register that end the wait for its `due` date.
fn met(slug: &str) -> &'static [&'static str] {
    match slug {
        "project" => &["completed", "cancelled"],
        "milestone"
        | "dfma-study"
        | "dfm-study"
        | "process-improvement"
        | "capacity-plan"
        | "knowledge-transfer"
        | "practical-training" => &["done", "cancelled"],
        "raid-item" | "pdca" => &["closed"],
        "research-topic" => &["done", "dropped"],
        "hypothesis" => &["supported", "refuted", "inconclusive"],
        "product-development" => &["released", "stopped"],
        "apqp-item" => &["done", "not_required"],
        "engineering-change" => &["rejected", "implemented", "verified"],
        "tooling" => &["approved", "in_use", "retired"],
        "capa" => &["implemented", "verified", "closed"],
        "validation-plan" => &["executed"],
        "compliance-requirement" => &["compliant", "not_applicable"],
        "training-need" => &["done"],
        "safety-measure" => &["done", "verified"],
        "lead" => &["won", "lost"],
        "quotation" => &["quoted", "won", "lost"],
        "purchase-order" => &["received", "cancelled"],
        "investment" | "improvement" => &["done", "rejected"],
        "objective" => &["achieved", "dropped"],
        "review" => &["held", "cancelled"],
        "product-life" => &["withdrawn"],
        "dvp-item" => &["passed", "failed", "cancelled"],
        _ => &["done", "completed", "closed", "cancelled"],
    }
}

/// Statuses that end a date which comes round again.
const ENDED: [&str; 8] = [
    "retired",
    "obsolete",
    "cancelled",
    "closed",
    "blocked",
    "converted",
    "not_interested",
    "declined",
];

/// One open record with a date.
struct Waiting {
    id: String,
    date: String,
    what: String,
    kind: String,
    status: String,
    responsible: String,
    /// The page that lists such records.
    page: &'static str,
}

fn waiting(row: &Row, date: &str, what: String, kind: &str, page: &'static str) -> Waiting {
    let responsible = field(Some(row), "responsible");
    Waiting {
        id: row.id.clone(),
        date: field(Some(row), date),
        what,
        kind: kind.to_owned(),
        status: field(Some(row), "status"),
        responsible: if responsible.is_empty() {
            field(Some(row), "owner")
        } else {
            responsible
        },
        page,
    }
}

/// The newest record of each name, by its date of `by`: a later check replaces an earlier one.
fn newest<'a>(records: &'a [Row], name: &str, by: &str) -> Vec<&'a Row> {
    let mut latest = BTreeMap::<String, &Row>::new();
    for row in records {
        let held = latest.entry(field(Some(row), name)).or_insert(row);
        if field(Some(row), by) >= field(Some(held), by) {
            *held = row;
        }
    }
    latest.into_values().collect()
}

impl DemoApp {
    fn all_of(&mut self, type_name: &str) -> Result<Vec<Row>, String> {
        let mut all = rows(&self.query_quality(type_name, None, None)?);
        all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        Ok(all)
    }

    fn all_waiting(&mut self) -> Result<Vec<Waiting>, String> {
        let mut found = Vec::new();
        for register in all_registers() {
            let dates: Vec<&str> = register
                .fields
                .iter()
                .filter(|item| {
                    matches!(item.name, "due" | "next" | "review")
                        && item.label.contains("YYYY-MM-DD")
                })
                .map(|item| item.name)
                .collect();
            if dates.is_empty() {
                continue;
            }
            let records = self.all_of(register.type_name)?;
            for date in dates {
                let comes_round = date != "due";
                let ends: &[&str] = if comes_round {
                    &ENDED
                } else {
                    met(register.slug)
                };
                // Records without a status are checks made again and again under one name.
                let listed = if comes_round && register.statuses.is_empty() {
                    newest(&records, register.primary, "date")
                } else {
                    records.iter().collect()
                };
                for row in listed {
                    if !ends.contains(&field(Some(row), "status").as_str()) {
                        found.push(waiting(
                            row,
                            date,
                            field(Some(row), register.primary),
                            register.singular,
                            register.page,
                        ));
                    }
                }
            }
        }

        for (type_name, date, kind, page, ends) in [
            (
                ACTION_TYPE,
                "due",
                "action",
                "actions",
                &["completed", "closed", "cancelled"][..],
            ),
            (
                PRODUCTION_ORDER_TYPE,
                "due",
                "production order",
                "production",
                &["completed", "cancelled"],
            ),
            (
                SALES_ORDER_TYPE,
                "delivery",
                "sales order",
                "sales",
                &["delivered", "cancelled"],
            ),
            (
                MAINTENANCE_TYPE,
                "planned",
                "maintenance",
                "maintenance",
                &["completed", "cancelled"],
            ),
        ] {
            for row in self.all_of(type_name)? {
                if !ends.contains(&field(Some(&row), "status").as_str()) {
                    found.push(waiting(&row, date, field(Some(&row), "title"), kind, page));
                }
            }
        }

        for row in self.all_of(VALIDATION_TEST_TYPE)? {
            let states: Vec<String> = STAGES
                .iter()
                .map(|(stage, _)| field(Some(&row), stage))
                .collect();
            if status_of(&states) != "Completed" {
                let mut item = waiting(
                    &row,
                    "due",
                    field(Some(&row), "name"),
                    "validation test",
                    "validation",
                );
                status_of(&states).clone_into(&mut item.status);
                found.push(item);
            }
        }

        for row in self.all_of(CLAIM_STEP_TYPE)? {
            if !crate::claims_model::is_finished(&field(Some(&row), "status")) {
                let step = field(Some(&row), "step");
                let title = STEPS
                    .iter()
                    .find(|known| known.id == step)
                    .map_or("", |known| known.name);
                let what = format!("{} step {step} {title}", field(Some(&row), "claim"));
                found.push(waiting(&row, "due", what, "claim step", "claims"));
            }
        }

        let calibrations = self.all_of(CALIBRATION_TYPE)?;
        for row in newest(&calibrations, "title", "date") {
            found.push(waiting(
                row,
                "next_due",
                field(Some(row), "title"),
                "calibration",
                "calibration",
            ));
        }
        let reviews = self.all_of(REVIEW_TYPE)?;
        if let Some(row) = reviews.iter().max_by_key(|row| field(Some(row), "date")) {
            found.push(waiting(
                row,
                "next",
                format!("review after {}", field(Some(row), "title")),
                "management review",
                "managementreview",
            ));
        }
        Ok(found)
    }

    /// `select` is a day, to see how things stand on it, or a record of the list.
    pub fn page_due_dates(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let asked = select.filter(|text| text.len() == 10 && parts(text).is_some());
        let today = asked.map_or_else(|| self.today(), str::to_owned);
        let day =
            |text: &str| parts(text).map(|(year, month, day)| days_from_civil(year, month, day));
        let now = day(&today).ok_or_else(|| format!("{today} is not a day"))?;

        let mut late = Vec::new();
        let mut soon = Vec::new();
        let mut later = 0;
        let mut unread = Vec::new();
        let all = self.all_waiting()?;
        for item in &all {
            if item.date.is_empty() {
                continue;
            }
            match day(&item.date) {
                None => unread.push(format!("{} {}: {}", item.id, item.what, item.date)),
                Some(due) if due < now => late.push((due - now, item)),
                Some(due) if due - now <= AHEAD => soon.push((due - now, item)),
                Some(_) => later += 1,
            }
        }
        for list in [&mut late, &mut soon] {
            list.sort_by(|a, b| (a.0, &a.1.id).cmp(&(b.0, &b.1.id)));
        }

        let lines = |list: &[(i64, &Waiting)]| {
            list.iter()
                .map(|(days, item)| TableRow {
                    id: item.id.clone(),
                    cells: vec![
                        Cell::Link(item.id.clone()),
                        Cell::text(item.date.clone()),
                        Cell::text(match *days {
                            0 => "today".to_owned(),
                            days if days < 0 => format!("{} late", -days),
                            days => format!("in {days}"),
                        }),
                        Cell::text(item.responsible.clone()),
                        Cell::text(item.what.clone()),
                        Cell::text(item.kind.clone()),
                        Cell::text(item.status.replace('_', " ")),
                    ],
                })
                .collect::<Vec<_>>()
        };
        let columns = [
            "ID",
            "Date",
            "Days",
            "Responsible",
            "What",
            "Kind",
            "Status",
        ];
        let detail = select.filter(|_| asked.is_none()).and_then(|id| {
            all.iter()
                .find(|item| item.id == id)
                .map(|item| DetailPanel {
                    title: format!("{} {id}", item.kind),
                    fields: vec![
                        ("What".to_owned(), Cell::text(item.what.clone())),
                        ("Date".to_owned(), Cell::text(item.date.clone())),
                        (
                            "Status".to_owned(),
                            Cell::text(item.status.replace('_', " ")),
                        ),
                        (
                            "Responsible".to_owned(),
                            Cell::text(item.responsible.clone()),
                        ),
                        ("Listed on page".to_owned(), Cell::text(item.page)),
                    ],
                })
        });
        let nobody: Vec<String> = late
            .iter()
            .filter(|(_, item)| item.responsible.is_empty())
            .map(|(_, item)| format!("{} {}", item.id, item.what))
            .collect();
        let mut findings = Vec::new();
        for (title, items) in [
            ("past their date with nobody named", nobody),
            ("dates that cannot be read", unread),
        ] {
            if !items.is_empty() {
                findings.push(Finding {
                    title: title.to_owned(),
                    items,
                });
            }
        }
        if late.is_empty() && soon.is_empty() {
            findings.push(Finding {
                title: format!("nothing open is past its date or due within {AHEAD} days"),
                items: Vec::new(),
            });
        }
        Ok(Page {
            id: "duedates".to_owned(),
            title: "Due and overdue".to_owned(),
            description: format!("Open records and their dates, as of {today}."),
            actions: Vec::new(),
            kpis: vec![
                kpi("Overdue", late.len(), "past their date", Tone::Red),
                kpi("Due soon", soon.len(), "within 30 days", Tone::Orange),
                kpi("Later", later, "more than 30 days", Tone::Blue),
            ],
            charts: Vec::new(),
            tables: vec![
                table("Overdue", &columns, lines(&late)),
                table("Due within 30 days", &columns, lines(&soon)),
            ],
            detail,
            findings,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registers_model::register_of_slug;

    #[test]
    fn every_status_that_ends_a_wait_is_a_status_of_its_register() {
        let mut checked = 0;
        for register in all_registers() {
            if register.statuses.is_empty()
                || !register.fields.iter().any(|item| item.name == "due")
            {
                continue;
            }
            let ends = met(register.slug);
            let known = |status: &&str| register.statuses.contains(status);
            assert!(ends.iter().any(known), "{}: nothing ends it", register.slug);
            // The fallback names words of several registers; a rule of its own names only its own.
            if ends != met("-") {
                assert!(ends.iter().all(known), "{}: {ends:?}", register.slug);
                checked += 1;
            }
        }
        assert!(checked > 15, "{checked}");
        assert!(register_of_slug("capa").is_some());
    }
}
