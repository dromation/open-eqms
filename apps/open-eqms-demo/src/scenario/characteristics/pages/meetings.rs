//! The items of the meetings of the teams: what is open, whose it is, and what the shifts
//! and the events cost in minutes of standstill.

use super::super::*;
use super::operations::{action, count, kpi, reason_words, table, totals_by};
use super::{field, rows};
use crate::operations_model::MEETING_ITEM_TYPE;
use crate::view_model::{Cell, Finding, Page, TableRow, Tone};

impl DemoApp {
    pub(super) fn page_meetings(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut items = rows(&self.query_quality(MEETING_ITEM_TYPE, None, None)?);
        items.sort_by_key(|item| (field(Some(item), "raised"), item.id.clone()));
        if let Some(id) = select {
            if !items.iter().any(|item| item.id == id) {
                return Err(format!("{id} is not a meeting item"));
            }
        }
        let open = items
            .iter()
            .filter(|item| item.text("realised").is_none())
            .count();
        let downtime = items
            .iter()
            .map(|item| item.number("downtime").unwrap_or(0.0))
            .sum::<f64>();
        let not_made = items
            .iter()
            .filter(|item| {
                matches!(
                    item.text("status").as_deref(),
                    Some("not_realised" | "partial")
                )
            })
            .count();
        let row = |item: &Row| TableRow {
            id: item.id.clone(),
            cells: vec![
                Cell::Link(item.id.clone()),
                Cell::text(reason_words(&field(Some(item), "meeting"))),
                Cell::text(field(Some(item), "raised")),
                Cell::text(field(Some(item), "line")),
                Cell::text(field(Some(item), "product")),
                Cell::text(field(Some(item), "title")),
                Cell::text(field(Some(item), "responsible")),
                Cell::text(field(Some(item), "department")),
                Cell::text(field(Some(item), "plan")),
                Cell::text(field(Some(item), "realised")),
                Cell::text(match item.text("status") {
                    Some(status) => reason_words(&status),
                    None => String::new(),
                }),
            ],
        };
        let mut page = Page {
            id: "meetings".to_owned(),
            title: "Meetings".to_owned(),
            description:
                "The items of the daily production meeting and of the weekly quality meeting."
                    .to_owned(),
            actions: vec![
                action("Production", "page production"),
                action("Claims", "page claims"),
                action("Meeting item", "log-meeting-item"),
                action("Close item", "close-meeting-item"),
                action(
                    crate::registers_model::CORRECT_LABEL,
                    "set-record meeting-item",
                ),
            ],
            kpis: vec![
                kpi("Items", items.len(), "recorded", Tone::Blue),
                kpi(
                    "Open",
                    open,
                    "not done yet",
                    if open > 0 { Tone::Orange } else { Tone::Green },
                ),
                kpi(
                    "Work orders not made in full",
                    not_made,
                    "not realised or partial",
                    if not_made > 0 { Tone::Red } else { Tone::Green },
                ),
                kpi("Standstill", count(downtime), "minutes", Tone::Blue),
                kpi(
                    "Effectiveness",
                    {
                        let told = items
                            .iter()
                            .filter(|item| item.text("status").is_some())
                            .count();
                        let made = items
                            .iter()
                            .filter(|item| item.text("status").as_deref() == Some("realised"))
                            .count();
                        super::operations::percent(made as f64, told as f64)
                    },
                    "work orders made in full, of those told",
                    Tone::Blue,
                ),
            ],
            charts: Vec::new(),
            tables: vec![table(
                "Meeting items",
                &[
                    "ID",
                    "Meeting",
                    "Raised",
                    "Line",
                    "Product",
                    "Topic",
                    "Responsible",
                    "Department",
                    "Plan",
                    "Done",
                    "Work order",
                ],
                items.iter().map(row).collect(),
            )],
            detail: None,
            findings: Vec::new(),
        };
        let pile = |meeting: &str| {
            items
                .iter()
                .filter(|item| {
                    item.text("realised").is_none()
                        && item.text("meeting").as_deref() == Some(meeting)
                })
                .cloned()
                .collect::<Vec<_>>()
        };
        for (meeting, title) in [
            ("production", "Open from the daily production meeting"),
            ("quality", "Open from the weekly quality meeting"),
        ] {
            let open = pile(meeting);
            if !open.is_empty() {
                page.tables.push(table(
                    title,
                    &["Responsible", "Open items", "Minutes of standstill"],
                    {
                        let mut by = BTreeMap::<String, (usize, f64)>::new();
                        for item in &open {
                            let entry = by.entry(field(Some(item), "responsible")).or_default();
                            entry.0 += 1;
                            entry.1 += item.number("downtime").unwrap_or(0.0);
                        }
                        by.into_iter()
                            .map(|(person, (number, minutes))| TableRow {
                                id: person.clone(),
                                cells: vec![
                                    Cell::text(if person.is_empty() {
                                        "nobody named".to_owned()
                                    } else {
                                        person
                                    }),
                                    Cell::text(number.to_string()),
                                    Cell::text(count(minutes)),
                                ],
                            })
                            .collect()
                    },
                ));
            }
        }
        let mut by_cause = BTreeMap::<String, (usize, f64)>::new();
        for item in &items {
            if let Some(cause) = item.text("cause") {
                let entry = by_cause.entry(cause).or_default();
                entry.0 += 1;
                entry.1 += item.number("downtime").unwrap_or(0.0);
            }
        }
        if !by_cause.is_empty() {
            let mut causes = by_cause.into_iter().collect::<Vec<_>>();
            causes.sort_by(|a, b| b.1 .1.total_cmp(&a.1 .1).then(b.1 .0.cmp(&a.1 .0)));
            page.tables.push(table(
                "By cause (5M+E), most standstill first",
                &["Cause", "Items", "Minutes of standstill"],
                causes
                    .into_iter()
                    .map(|(cause, (number, minutes))| TableRow {
                        id: cause.clone(),
                        cells: vec![
                            Cell::text(cause),
                            Cell::text(number.to_string()),
                            Cell::text(count(minutes)),
                        ],
                    })
                    .collect(),
            ));
        }
        let by_line = totals_by(&items, "line", "downtime");
        if by_line.iter().any(|(_, minutes, _)| *minutes > 0.0) {
            page.tables.push(table(
                "Standstill by line",
                &["Line", "Minutes", "Items"],
                by_line
                    .iter()
                    .filter(|(_, minutes, _)| *minutes > 0.0)
                    .map(|(line, minutes, number)| TableRow {
                        id: line.clone(),
                        cells: vec![
                            Cell::text(line.clone()),
                            Cell::text(count(*minutes)),
                            Cell::text(number.to_string()),
                        ],
                    })
                    .collect(),
            ));
        }
        if items.is_empty() {
            page.findings.push(Finding {
                title: "no meeting item yet: use Meeting item, or log-meeting-item".to_owned(),
                items: Vec::new(),
            });
        }
        Ok(page)
    }
}
