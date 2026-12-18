//! The PPAP page after the owner's Open PPAP HTML application: parts, their submissions at a
//! level, and the 18 elements of a submission with what the level asks, the document that answers
//! each and whether the submission is ready.

use super::super::*;
use super::operations::{action, kpi, table};
use super::{field, rows};
use crate::ppap_model::{
    element, requirement_at, status_name, ELEMENT_TYPE, PART_TYPE, SUBMISSION_TYPE,
};
use crate::view_model::TableRow;
use crate::view_model::{Cell, DetailPanel, Finding, Page, Tone};

fn status_cell(status: &str) -> Cell {
    Cell::Pill(
        status_name(status).to_owned(),
        match status {
            "submit" => Tone::Blue,
            "customer" => Tone::Orange,
            _ => Tone::Green,
        },
    )
}

fn result_cell(result: &str) -> Cell {
    Cell::Pill(
        result.to_owned(),
        match result {
            "approved" => Tone::Green,
            "rejected" => Tone::Red,
            _ => Tone::Orange,
        },
    )
}

/// Whether an element must be shown to the customer: it is asked and has no document yet.
fn needs_document(row: &Row) -> bool {
    matches!(field(Some(row), "status").as_str(), "submit" | "customer")
}

/// Whether an element has its document: a file was given for it, or `make-ppap` makes it from
/// the records (the warrant from the submission itself).
fn has_document(row: &Row) -> bool {
    use super::super::project_documents::PPAP_ELEMENT_DOCUMENTS;
    let key = field(Some(row), "element");
    row.text("file").is_some()
        || key == "psw"
        || PPAP_ELEMENT_DOCUMENTS
            .iter()
            .any(|template| template.id == key)
}

impl DemoApp {
    pub fn page_ppap(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut parts = rows(&self.query_quality(PART_TYPE, None, None)?);
        parts.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let mut submissions = rows(&self.query_quality(SUBMISSION_TYPE, None, None)?);
        submissions.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let mut elements = rows(&self.query_quality(ELEMENT_TYPE, None, None)?);
        elements.sort_by_key(|row| {
            (
                field(Some(row), "submission"),
                element(&field(Some(row), "element")).map_or(99, |e| e.number),
            )
        });
        let of_submission = |id: &str| {
            elements
                .iter()
                .filter(|row| row.text("submission").as_deref() == Some(id))
                .collect::<Vec<_>>()
        };
        let ready = |id: &str| {
            let mine = of_submission(id);
            let needed = mine.iter().filter(|row| needs_document(row)).count();
            let done = mine
                .iter()
                .filter(|row| needs_document(row) && has_document(row))
                .count();
            (done, needed)
        };

        // What is picked: a part, a submission or an element; the submission shown follows.
        let picked_element = select.and_then(|id| elements.iter().find(|row| row.id == id));
        let picked_submission = match (select, picked_element) {
            (_, Some(row)) => row.text("submission"),
            (Some(id), None) if submissions.iter().any(|row| row.id == id) => Some(id.to_owned()),
            (Some(id), None) if parts.iter().any(|row| row.id == id) => submissions
                .iter()
                .rev()
                .find(|row| row.text("part").as_deref() == Some(id))
                .map(|row| row.id.clone()),
            (Some(id), None) => {
                return Err(format!("{id} is not a PPAP part, submission or element"))
            }
            (None, _) => submissions.first().map(|row| row.id.clone()),
        };

        let part_rows = parts
            .iter()
            .map(|part| TableRow {
                id: part.id.clone(),
                cells: vec![
                    Cell::Link(part.id.clone()),
                    Cell::text(field(Some(part), "part_number")),
                    Cell::text(field(Some(part), "part_name")),
                    Cell::text(field(Some(part), "customer")),
                    Cell::text(field(Some(part), "supplier_name")),
                    Cell::text(
                        submissions
                            .iter()
                            .filter(|row| row.text("part").as_deref() == Some(part.id.as_str()))
                            .count()
                            .to_string(),
                    ),
                ],
            })
            .collect::<Vec<_>>();
        let submission_rows = submissions
            .iter()
            .map(|row| {
                let (done, needed) = ready(&row.id);
                TableRow {
                    id: row.id.clone(),
                    cells: vec![
                        Cell::Link(row.id.clone()),
                        Cell::Link(field(Some(row), "part")),
                        Cell::text(format!("Level {}", field(Some(row), "level"))),
                        Cell::text(field(Some(row), "revision")),
                        Cell::text(field(Some(row), "reason")),
                        result_cell(&field(Some(row), "result")),
                        Cell::text(format!("{done} of {needed} documents")),
                    ],
                }
            })
            .collect::<Vec<_>>();

        let mut tables = vec![
            table(
                "Submissions",
                &[
                    "ID", "Part", "Level", "Revision", "Reason", "Result", "Ready",
                ],
                submission_rows,
            ),
            table(
                "Parts",
                &[
                    "ID",
                    "Part number",
                    "Part name",
                    "Customer",
                    "Supplier",
                    "Submissions",
                ],
                part_rows,
            ),
        ];
        let shown = picked_submission
            .as_deref()
            .and_then(|id| submissions.iter().find(|row| row.id == id));
        if let Some(submission) = shown {
            let level = field(Some(submission), "level");
            tables.push(table(
                &format!("The 18 elements of {} (level {level})", submission.id),
                &[
                    "ID",
                    "No",
                    "Element",
                    "Level asks",
                    "Now",
                    "In submission",
                    "Document",
                ],
                of_submission(&submission.id)
                    .into_iter()
                    .map(|row| {
                        let key = field(Some(row), "element");
                        let known = element(&key);
                        TableRow {
                            id: row.id.clone(),
                            cells: vec![
                                Cell::Link(row.id.clone()),
                                Cell::text(known.map_or(0, |e| e.number).to_string()),
                                Cell::text(known.map_or(key.as_str(), |e| e.name)),
                                Cell::text(known.map_or("", |e| {
                                    status_name(requirement_at(e, &level).value())
                                })),
                                status_cell(&field(Some(row), "status")),
                                Cell::text(field(Some(row), "include")),
                                Cell::text(field(Some(row), "file")),
                            ],
                        }
                    })
                    .collect(),
            ));
        }

        let detail = if let Some(row) = picked_element {
            let key = field(Some(row), "element");
            Some(DetailPanel {
                title: format!("Element {}", row.id),
                fields: vec![
                    (
                        "Element".to_owned(),
                        Cell::text(
                            element(&key)
                                .map_or(key.clone(), |e| format!("{} {}", e.number, e.name)),
                        ),
                    ),
                    (
                        "Submission".to_owned(),
                        Cell::Link(field(Some(row), "submission")),
                    ),
                    ("Now".to_owned(), status_cell(&field(Some(row), "status"))),
                    (
                        "In submission".to_owned(),
                        Cell::text(field(Some(row), "include")),
                    ),
                    ("Document".to_owned(), Cell::text(field(Some(row), "file"))),
                    ("Notes".to_owned(), Cell::text(field(Some(row), "notes"))),
                ],
            })
        } else {
            shown.map(|submission| {
                let part = parts
                    .iter()
                    .find(|part| Some(part.id.as_str()) == submission.text("part").as_deref());
                let (done, needed) = ready(&submission.id);
                DetailPanel {
                    title: format!("Submission {}", submission.id),
                    fields: vec![
                        (
                            "Part".to_owned(),
                            Cell::text(format!(
                                "{} {} ({})",
                                field(part, "part_number"),
                                field(part, "part_name"),
                                field(part, "customer")
                            )),
                        ),
                        (
                            "Level".to_owned(),
                            Cell::text(field(Some(submission), "level")),
                        ),
                        (
                            "Revision".to_owned(),
                            Cell::text(field(Some(submission), "revision")),
                        ),
                        (
                            "Reason".to_owned(),
                            Cell::text(field(Some(submission), "reason")),
                        ),
                        (
                            "Result".to_owned(),
                            result_cell(&field(Some(submission), "result")),
                        ),
                        (
                            "Ready".to_owned(),
                            Cell::text(format!("{done} of {needed} documents the level asks for")),
                        ),
                    ],
                }
            })
        };

        let approved = submissions
            .iter()
            .filter(|row| field(Some(row), "result") == "approved")
            .count();
        let missing = submissions
            .iter()
            .map(|row| {
                let (done, needed) = ready(&row.id);
                needed - done
            })
            .sum::<usize>();
        let mut page = Page {
            id: "ppap".to_owned(),
            title: "PPAP & product approval".to_owned(),
            description: "Parts, their submissions at a level from 1 to 5, and the 18 elements of each submission, as in Open PPAP.".to_owned(),
            actions: {
                let mut actions = vec![
                    action("New PPAP part", "add-ppap-part"),
                    action("New submission", "add-ppap-submission"),
                    action("Set element", "set-ppap-element"),
                    action("Submission result", "set-ppap-result"),
                ];
                // The documents of the submission shown, made for its level.
                if let Some(submission) = shown {
                    actions.push(action(
                        "Make PPAP documents",
                        &format!("make-ppap {}", submission.id),
                    ));
                }
                actions
            },
            kpis: vec![
                kpi("Parts", parts.len(), "in PPAP", Tone::Blue),
                kpi("Submissions", submissions.len(), "all levels", Tone::Blue),
                kpi("Approved", approved, "result", Tone::Green),
                kpi("Not approved", submissions.len() - approved, "rejected or interim", Tone::Orange),
                kpi("Documents missing", missing, "asked, not given, not made from records", Tone::Red),
            ],
            charts: Vec::new(),
            tables,
            detail,
            findings: Vec::new(),
        };
        if parts.is_empty() {
            page.findings.push(Finding {
                title: "no part yet: use New PPAP part".to_owned(),
                items: Vec::new(),
            });
        }
        for submission in &submissions {
            let lacking = of_submission(&submission.id)
                .into_iter()
                .filter(|row| needs_document(row) && !has_document(row))
                .map(|row| {
                    let key = field(Some(row), "element");
                    format!(
                        "{} {}",
                        row.id,
                        element(&key).map_or(key.as_str(), |e| e.name)
                    )
                })
                .collect::<Vec<_>>();
            if !lacking.is_empty() {
                page.findings.push(Finding {
                    title: format!(
                        "{} still lacks the documents the level asks for",
                        submission.id
                    ),
                    items: lacking,
                });
            }
        }
        Ok(page)
    }
}
