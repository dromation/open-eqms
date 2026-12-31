//! The page `lessons`: what was learned from the claims, so that "have we seen this before" has an
//! answer. A lesson is not a separate document (PRS-000, Appendix B.4): it is put together from
//! the claim, its causes and its steps, with the parts that the claim does not hold (the escape
//! point, the horizontal deployment, the check that it worked, ...) entered as a record of the
//! register `lesson`, which says who wrote it (a person or an AI suggestion) and its status.

use super::super::*;
use super::operations::table;
use super::{field, rows};
use crate::claims_model::{CLAIM_PATTERNS, END_STEP};
use crate::view_model::{Cell, DetailPanel, Finding, Kpi, Page, TableRow, Tone};

const TYPE: &str = "registry.lesson";

/// The fields of the lesson record that a complete lesson has, with their names on the page.
const WANTED: [(&str, &str); 5] = [
    ("escape", "Escape point (why it was not detected)"),
    ("containment", "Containment (and its removal)"),
    (
        "horizontal",
        "Horizontal deployment (other lines and products checked)",
    ),
    (
        "documents",
        "Updated documents (PFMEA, control plan, instructions)",
    ),
    ("effectiveness", "Effectiveness check"),
];

fn pattern_words(id: &str) -> String {
    CLAIM_PATTERNS
        .iter()
        .find(|(known, _, _)| *known == id)
        .map_or_else(|| id.to_owned(), |(_, words, _)| (*words).to_owned())
}

fn joined<'a>(parts: impl Iterator<Item = &'a str>) -> String {
    parts
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("; ")
}

impl DemoApp {
    /// The identities of the lesson records.
    pub(crate) fn lesson_ids(&self) -> Result<Vec<String>, String> {
        Ok(rows(&self.query_quality(TYPE, None, None)?)
            .into_iter()
            .map(|row| row.id)
            .collect())
    }

    pub(super) fn page_lessons(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let claims = self.read_claims()?;
        let mut records = rows(&self.query_quality(TYPE, None, None)?);
        records.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        // A row picked here is a claim or a lesson record; the register knows only the latter.
        let claim_picked = select.filter(|id| claims.iter().any(|view| view.claim.id == *id));
        let record_picked = select.filter(|_| claim_picked.is_none());
        let mut page = self.page_register("lessons", record_picked)?;
        page.charts.clear();
        page.findings.clear();
        // The newest record of a claim that is not obsolete is the one that counts.
        let lesson_of = |claim: &str| {
            records.iter().rev().find(|row| {
                field(Some(row), "claim").trim() == claim
                    && field(Some(row), "status") != "obsolete"
            })
        };

        let closed = claims
            .iter()
            .filter(|view| view.state() == "closed")
            .count();
        let written = claims
            .iter()
            .filter(|view| lesson_of(&view.claim.id).is_some())
            .count();
        let verified = claims
            .iter()
            .filter(|view| {
                lesson_of(&view.claim.id).is_some_and(|row| {
                    matches!(field(Some(row), "status").as_str(), "verified" | "closed")
                })
            })
            .count();
        let kpi = |label: &str, value: usize, foot: &str, tone: Tone| Kpi {
            label: label.to_owned(),
            value: value.to_string(),
            foot: foot.to_owned(),
            tone,
        };
        page.kpis = vec![
            kpi("Claims", claims.len(), "all", Tone::Blue),
            kpi("Closed", closed, "claims", Tone::Blue),
            kpi("With a lesson", written, "claims", Tone::Green),
            kpi("Verified", verified, "lessons", Tone::Green),
        ];

        page.tables.push(table(
            "Claims and their lessons",
            &[
                "ID",
                "Claim",
                "Customer",
                "Defect",
                "Product / line",
                "State",
                "Lesson",
            ],
            claims
                .iter()
                .map(|view| {
                    let lesson = lesson_of(&view.claim.id);
                    TableRow {
                        id: view.claim.id.clone(),
                        cells: vec![
                            Cell::text(&view.claim.id),
                            Cell::text(field(Some(&view.claim), "title")),
                            Cell::text(field(Some(&view.claim), "customer")),
                            Cell::text(pattern_words(&view.pattern())),
                            Cell::text(joined(
                                [
                                    field(Some(&view.claim), "product").as_str(),
                                    field(Some(&view.claim), "line").as_str(),
                                ]
                                .into_iter(),
                            )),
                            Cell::text(view.state()),
                            lesson.map_or_else(
                                || Cell::Pill("not written".to_owned(), Tone::Orange),
                                |row| {
                                    Cell::Pill(
                                        format!(
                                            "{} {}",
                                            row.id,
                                            field(Some(row), "status").replace('_', " ")
                                        ),
                                        Tone::Green,
                                    )
                                },
                            ),
                        ],
                    }
                })
                .collect(),
        ));

        // Have we seen this before: the defects that came more than once, with what was learned.
        let mut patterns: Vec<String> = claims.iter().map(|view| view.pattern()).collect();
        patterns.sort();
        patterns.dedup();
        let again: Vec<TableRow> = patterns
            .iter()
            .filter_map(|pattern| {
                let same: Vec<_> = claims
                    .iter()
                    .filter(|view| &view.pattern() == pattern)
                    .collect();
                if same.len() < 2 {
                    return None;
                }
                let learned: Vec<String> = same
                    .iter()
                    .map(|view| field(Some(&view.claim), "lessons"))
                    .filter(|text| !text.is_empty())
                    .collect();
                Some(TableRow {
                    id: String::new(),
                    cells: vec![
                        Cell::text(pattern_words(pattern)),
                        Cell::text(same.len().to_string()),
                        Cell::text(
                            same.iter()
                                .map(|view| view.claim.id.as_str())
                                .collect::<Vec<_>>()
                                .join(", "),
                        ),
                        Cell::text(joined(learned.iter().map(String::as_str))),
                    ],
                })
            })
            .collect();
        if !again.is_empty() {
            page.tables.push(table(
                "Seen before (defects that came more than once)",
                &["Defect", "Claims", "Which", "What was learned"],
                again,
            ));
        }

        // The whole lesson of the picked claim, or of the claim of the picked record.
        let shown = claim_picked
            .map(str::to_owned)
            .or_else(|| {
                record_picked.and_then(|id| {
                    records
                        .iter()
                        .find(|row| row.id == id)
                        .map(|row| field(Some(row), "claim").trim().to_owned())
                })
            })
            .or_else(|| claims.last().map(|view| view.claim.id.clone()));
        if let Some(view) = shown.and_then(|id| claims.iter().find(|view| view.claim.id == id)) {
            let claim = Some(&view.claim);
            let mut fields = vec![
                ("Claim".to_owned(), Cell::Link(view.claim.id.clone())),
                ("Customer".to_owned(), Cell::text(field(claim, "customer"))),
                ("Received".to_owned(), Cell::text(field(claim, "received"))),
                (
                    "Problem".to_owned(),
                    Cell::text(joined(
                        [
                            field(claim, "title").as_str(),
                            field(claim, "description").as_str(),
                            pattern_words(&view.pattern()).as_str(),
                        ]
                        .into_iter(),
                    )),
                ),
                (
                    "Line / process".to_owned(),
                    Cell::text(joined(
                        [
                            field(claim, "line").as_str(),
                            field(claim, "work_order").as_str(),
                        ]
                        .into_iter(),
                    )),
                ),
            ];
            let causes: Vec<String> = view
                .causes
                .iter()
                .map(|cause| {
                    format!(
                        "{} <- {} ({})",
                        field(Some(cause), "failure"),
                        field(Some(cause), "cause"),
                        field(Some(cause), "category")
                    )
                })
                .collect();
            fields.push((
                "Causes".to_owned(),
                Cell::text(joined(causes.iter().map(String::as_str))),
            ));
            let actions: Vec<String> = view
                .causes
                .iter()
                .map(|cause| field(Some(cause), "action"))
                .collect();
            fields.push((
                "Corrective and preventive actions".to_owned(),
                Cell::text(joined(actions.iter().map(String::as_str))),
            ));
            let eight_d = view
                .step_row("3-3")
                .map(|row| field(Some(row), "evidence"))
                .unwrap_or_default();
            fields.push(("8D report".to_owned(), Cell::text(eight_d)));
            fields.push((
                "What was learned".to_owned(),
                Cell::text(field(claim, "lessons")),
            ));
            let closing = view
                .step_row(END_STEP)
                .map(|row| field(Some(row), "status"))
                .unwrap_or_default();
            if closing != "done" {
                fields.push((
                    "Closing".to_owned(),
                    Cell::text("the claim is not closed yet"),
                ));
            }
            if let Some(row) = lesson_of(&view.claim.id) {
                for (name, label) in WANTED {
                    fields.push((label.to_owned(), Cell::text(field(Some(row), name))));
                }
                fields.push((
                    "Applies to".to_owned(),
                    Cell::text(field(Some(row), "applicability")),
                ));
                fields.push((
                    "Written by".to_owned(),
                    Cell::text(if field(Some(row), "source") == "ai-suggestion" {
                        "AI suggestion (not approved by a person)".to_owned()
                    } else {
                        "a person".to_owned()
                    }),
                ));
            }
            page.detail = Some(DetailPanel {
                title: format!("Lesson of {} {}", view.claim.id, field(claim, "title")),
                fields,
            });
        }

        let without: Vec<String> = claims
            .iter()
            .filter(|view| view.state() == "closed" && lesson_of(&view.claim.id).is_none())
            .map(|view| format!("{} {}", view.claim.id, field(Some(&view.claim), "title")))
            .collect();
        if !without.is_empty() {
            page.findings.push(Finding {
                title: "Closed claims whose lesson is not written yet (press New lesson)"
                    .to_owned(),
                items: without,
            });
        }
        let incomplete: Vec<String> = claims
            .iter()
            .filter_map(|view| {
                let row = lesson_of(&view.claim.id)?;
                let missing: Vec<&str> = WANTED
                    .iter()
                    .filter(|(name, _)| field(Some(row), name).trim().is_empty())
                    .map(|(_, label)| *label)
                    .collect();
                (!missing.is_empty()).then(|| format!("{}: {}", view.claim.id, missing.join(", ")))
            })
            .collect();
        if !incomplete.is_empty() {
            page.findings.push(Finding {
                title: "Lessons that do not say everything yet".to_owned(),
                items: incomplete,
            });
        }
        let lost: Vec<String> = records
            .iter()
            .filter(|row| {
                let named = field(Some(row), "claim");
                !claims.iter().any(|view| view.claim.id == named.trim())
            })
            .map(|row| {
                format!(
                    "{}: there is no claim {}",
                    row.id,
                    field(Some(row), "claim")
                )
            })
            .collect();
        if !lost.is_empty() {
            page.findings.push(Finding {
                title: "Lesson records that name no claim".to_owned(),
                items: lost,
            });
        }
        page.findings.push(Finding {
            title: "How it works".to_owned(),
            items: vec![
                "A lesson is put together from the claim, its causes and its closing words. Press New lesson and give the claim (its id) to add what the claim does not hold: escape point, containment, other lines checked, documents updated, the check that it worked, where it applies.".to_owned(),
                "Change its status as the work goes on: draft, actions in progress, verified, closed, obsolete. A record that is obsolete no longer counts.".to_owned(),
                "A lesson written by an AI is marked as a suggestion; an AI cannot approve, change or close one.".to_owned(),
            ],
        });
        Ok(page)
    }
}
