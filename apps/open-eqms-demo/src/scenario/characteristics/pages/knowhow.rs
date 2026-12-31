//! The page `knowhow`: what the organization knows, whether it is proven, who can apply it,
//! whether it was used again and whether the problem came back (PRS-000, Sections 16 to 18).
//! A know-how record names where it came from (a lesson or a claim) and the skill it takes;
//! a reuse record says where it was used again and whether it worked. Every figure here is a
//! count over records by the rule written beside it; there is no score.

use super::super::*;
use super::operations::table;
use super::{field, rows};
use crate::view_model::{Cell, DetailPanel, Finding, Kpi, Page, TableRow, Tone};

const TYPE: &str = "registry.know_how";
const REUSE_TYPE: &str = "registry.know_how_reuse";

/// The level of a skill from which a person can apply something alone (as in the coverage matrix).
const ALONE: f64 = 3.0;

/// The statuses from which the action of a know-how is verified.
const VERIFIED: [&str; 4] = [
    "verified_action",
    "lesson_learned",
    "reusable",
    "under_review",
];

/// What a record has to say before it is documented.
const WANTED: [(&str, &str); 5] = [
    ("cause", "cause"),
    ("action", "action"),
    ("evidence", "evidence"),
    ("applicability", "where it applies"),
    ("authority", "who is responsible"),
];

impl DemoApp {
    /// The identities of the know-how and reuse records.
    pub(crate) fn know_how_ids(&self) -> Result<Vec<String>, String> {
        let mut ids: Vec<String> = rows(&self.query_quality(TYPE, None, None)?)
            .into_iter()
            .map(|row| row.id)
            .collect();
        ids.extend(
            rows(&self.query_quality(REUSE_TYPE, None, None)?)
                .into_iter()
                .map(|row| row.id),
        );
        Ok(ids)
    }

    pub(super) fn page_know_how(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut page = self.page_register("knowhow", select)?;
        page.charts.clear();
        page.findings.clear();
        page.actions.push(crate::view_model::PageAction {
            label: "New reuse of know-how".to_owned(),
            command: "add-record know-how-reuse".to_owned(),
        });
        let mut records = rows(&self.query_quality(TYPE, None, None)?);
        records.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let reuses = rows(&self.query_quality(REUSE_TYPE, None, None)?);
        let claims = self.read_claims()?;
        let lessons = rows(&self.query_quality("registry.lesson", None, None)?);
        // The latest rating of a person for a skill is the one that holds.
        let mut ratings = rows(&self.query_quality("registry.skill", None, None)?);
        ratings.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let mut levels = BTreeMap::new();
        for row in &ratings {
            levels.insert(
                (
                    field(Some(row), "skill").trim().to_lowercase(),
                    field(Some(row), "name"),
                ),
                row.number("level").unwrap_or(0.0),
            );
        }
        let who = |skill: &str| -> Vec<String> {
            let skill = skill.trim().to_lowercase();
            levels
                .iter()
                .filter(|((known, _), level)| *known == skill && **level >= ALONE)
                .map(|((_, person), _)| person.clone())
                .collect()
        };
        // The claim a source names: a claim itself, or the claim of a lesson.
        let claim_of = |source: &str| {
            let source = source.trim();
            let claim = lessons
                .iter()
                .find(|row| row.id == source)
                .map(|row| field(Some(row), "claim"))
                .unwrap_or_else(|| source.to_owned());
            claims.iter().find(|view| view.claim.id == claim.trim())
        };
        // Claims of the same defect received after the know-how was confirmed.
        let came_back = |row: &Row| -> Option<usize> {
            let confirmed = field(Some(row), "confirmed");
            if confirmed.trim().is_empty() {
                return None;
            }
            let from = claim_of(&field(Some(row), "source_record"))?;
            let pattern = from.pattern();
            Some(
                claims
                    .iter()
                    .filter(|view| {
                        view.claim.id != from.claim.id
                            && view.pattern() == pattern
                            && field(Some(&view.claim), "received") > confirmed
                    })
                    .count(),
            )
        };

        let live: Vec<_> = records
            .iter()
            .filter(|row| field(Some(row), "status") != "superseded")
            .collect();
        let proven = live
            .iter()
            .filter(|row| {
                VERIFIED.contains(&field(Some(row), "status").as_str())
                    && !field(Some(row), "evidence").trim().is_empty()
            })
            .count();
        let covered: Vec<usize> = live
            .iter()
            .map(|row| {
                let skill = field(Some(row), "skill");
                if skill.trim().is_empty() {
                    0
                } else {
                    who(&skill).len()
                }
            })
            .collect();
        let many = covered.iter().filter(|count| **count >= 2).count();
        let one = covered.iter().filter(|count| **count == 1).count();
        let none = covered.iter().filter(|count| **count == 0).count();
        let thin = live
            .iter()
            .filter(|row| {
                WANTED
                    .iter()
                    .any(|(name, _)| field(Some(row), name).trim().is_empty())
            })
            .count();
        let used: Vec<_> = live
            .iter()
            .filter(|row| {
                reuses
                    .iter()
                    .any(|reuse| field(Some(reuse), "knowhow") == row.id)
            })
            .collect();
        let checked: Vec<_> = reuses
            .iter()
            .filter(|reuse| field(Some(reuse), "outcome") != "not_checked")
            .collect();
        let worked = checked
            .iter()
            .filter(|reuse| field(Some(reuse), "outcome") == "worked")
            .count();
        let returned = live
            .iter()
            .filter(|row| came_back(row).is_some_and(|count| count > 0))
            .count();
        let kpi = |label: &str, value: String, foot: &str, tone: Tone| Kpi {
            label: label.to_owned(),
            value,
            foot: foot.to_owned(),
            tone,
        };
        page.kpis = vec![
            kpi(
                "Know-how",
                live.len().to_string(),
                "not superseded",
                Tone::Blue,
            ),
            kpi(
                "Proven",
                proven.to_string(),
                "action and evidence",
                Tone::Green,
            ),
            kpi(
                "Two or more",
                many.to_string(),
                "can apply it alone",
                Tone::Green,
            ),
            kpi(
                "On one person",
                one.to_string(),
                "one can apply it",
                if one > 0 { Tone::Orange } else { Tone::Green },
            ),
            kpi(
                "Nobody",
                none.to_string(),
                "nobody at level 3",
                if none > 0 { Tone::Red } else { Tone::Green },
            ),
            kpi(
                "Thinly written",
                thin.to_string(),
                "something is missing",
                if thin > 0 { Tone::Orange } else { Tone::Green },
            ),
            kpi(
                "Used again",
                format!("{} of {}", used.len(), live.len()),
                &format!("{worked} of {} uses worked", checked.len()),
                Tone::Blue,
            ),
            kpi(
                "Came back",
                returned.to_string(),
                "claimed again",
                if returned > 0 { Tone::Red } else { Tone::Green },
            ),
        ];

        page.tables.push(table(
            "What we know",
            &[
                "ID",
                "Know-how",
                "Status",
                "Came from",
                "Proven",
                "Can apply it alone",
                "Used again",
                "Came back",
            ],
            records
                .iter()
                .map(|row| {
                    let status = field(Some(row), "status");
                    let skill = field(Some(row), "skill");
                    let people = if skill.trim().is_empty() {
                        Vec::new()
                    } else {
                        who(&skill)
                    };
                    let uses = reuses
                        .iter()
                        .filter(|reuse| field(Some(reuse), "knowhow") == row.id)
                        .count();
                    let is_proven = VERIFIED.contains(&status.as_str())
                        && !field(Some(row), "evidence").trim().is_empty();
                    TableRow {
                        id: row.id.clone(),
                        cells: vec![
                            Cell::text(&row.id),
                            Cell::text(field(Some(row), "name")),
                            Cell::text(status.replace('_', " ")),
                            Cell::text(field(Some(row), "source_record")),
                            Cell::Pill(
                                if is_proven { "yes" } else { "not yet" }.to_owned(),
                                if is_proven { Tone::Green } else { Tone::Orange },
                            ),
                            Cell::text(people.join(", ")),
                            Cell::text(uses.to_string()),
                            Cell::text(
                                came_back(row)
                                    .map_or_else(|| "-".to_owned(), |count| count.to_string()),
                            ),
                        ],
                    }
                })
                .collect(),
        ));

        // What leaves with a person: the know-how only they can apply.
        let mut alone: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for row in &live {
            let skill = field(Some(row), "skill");
            if skill.trim().is_empty() {
                continue;
            }
            if let [person] = who(&skill).as_slice() {
                alone
                    .entry(person.clone())
                    .or_default()
                    .push(row.id.clone());
            }
        }
        if !alone.is_empty() {
            page.tables.push(table(
                "What would leave with one person",
                &["Person", "Know-how only they can apply", "Which"],
                alone
                    .iter()
                    .map(|(person, ids)| TableRow {
                        id: String::new(),
                        cells: vec![
                            Cell::text(person),
                            Cell::text(ids.len().to_string()),
                            Cell::text(ids.join(", ")),
                        ],
                    })
                    .collect(),
            ));
        }

        // What speaks for the value of each know-how (PRS-000 Section 19): counts and what
        // was entered with its evidence, never a sum of money for the knowledge itself.
        let mut uncounted = Vec::new();
        let mut fragile: Vec<(f64, String)> = Vec::new();
        let mut protect = Vec::new();
        let value_rows: Vec<TableRow> = live
            .iter()
            .map(|row| {
                let skill = field(Some(row), "skill");
                let holders = if skill.trim().is_empty() {
                    0
                } else {
                    who(&skill).len()
                };
                let (mut worked, mut saved) = (0, 0.0);
                for reuse in reuses
                    .iter()
                    .filter(|reuse| field(Some(reuse), "knowhow") == row.id)
                {
                    let held = field(Some(reuse), "outcome") == "worked";
                    worked += usize::from(held);
                    let Some(saving) = reuse.number("saving") else {
                        continue;
                    };
                    if held && !field(Some(reuse), "saving_evidence").trim().is_empty() {
                        saved += saving;
                    } else {
                        uncounted.push(format!(
                            "{}: {saving} for {} is not counted: it needs a use that worked and its evidence",
                            reuse.id, row.id
                        ));
                    }
                }
                let hours = row.number("replacement_hours");
                let named = format!("{} {}", row.id, field(Some(row), "name"));
                if let Some(hours) = hours.filter(|hours| *hours > 0.0 && holders < 2) {
                    fragile.push((
                        hours,
                        format!("{named}: {hours} hours to work out again, {holders} can apply it"),
                    ));
                }
                if field(Some(row), "ip") == "to_protect" {
                    protect.push(named);
                }
                TableRow {
                    id: row.id.clone(),
                    cells: vec![
                        Cell::text(&row.id),
                        Cell::text(field(Some(row), "name")),
                        Cell::text(holders.to_string()),
                        Cell::text(worked.to_string()),
                        Cell::text(
                            came_back(row)
                                .map_or_else(|| "-".to_owned(), |count| count.to_string()),
                        ),
                        Cell::text(hours.map_or_else(String::new, |hours| hours.to_string())),
                        Cell::text(if saved > 0.0 {
                            saved.to_string()
                        } else {
                            String::new()
                        }),
                        Cell::text(field(Some(row), "ip").replace('_', " ")),
                    ],
                }
            })
            .collect();
        if !value_rows.is_empty() {
            page.tables.push(table(
                "What speaks for its value",
                &[
                    "ID",
                    "Know-how",
                    "Can apply it alone",
                    "Uses that worked",
                    "Came back",
                    "Hours to work out again",
                    "Savings shown",
                    "Intellectual property",
                ],
                value_rows,
            ));
            // The most to lose first.
            fragile.sort_by(|a, b| b.0.total_cmp(&a.0));
            let said = |title: &str, items: Vec<String>| Finding {
                title: title.to_owned(),
                items,
            };
            if !fragile.is_empty() {
                page.findings.push(said(
                    "costly to work out again and held by one person or nobody",
                    fragile.into_iter().map(|(_, line)| line).collect(),
                ));
            }
            if !uncounted.is_empty() {
                page.findings.push(said("savings not counted", uncounted));
            }
            if !protect.is_empty() {
                page.findings.push(said("marked to be protected", protect));
            }
            page.findings.push(said(
                "What these figures are",
                vec![
                    "Indicators from the records, not an accounting valuation of knowledge. The organization owns its knowledge; nothing here is shared outside it.".to_owned(),
                ],
            ));
        }

        if let Some(row) = select
            .or_else(|| records.first().map(|row| row.id.as_str()))
            .and_then(|id| records.iter().find(|row| row.id == id))
        {
            let skill = field(Some(row), "skill");
            let mut fields = Vec::new();
            for (name, label) in [
                ("name", "Know-how"),
                ("problem", "Problem"),
                ("cause", "Cause and mechanism"),
                ("action", "Action"),
                ("evidence", "Evidence"),
                ("applicability", "Where it applies"),
                ("source_record", "Came from (lesson or claim)"),
                ("skill", "Skill it takes"),
                ("authority", "Responsible"),
                ("confirmed", "Confirmed on"),
                ("review", "Review by"),
                ("impact", "Business effect"),
            ] {
                fields.push((label.to_owned(), Cell::text(field(Some(row), name))));
            }
            fields.push((
                "Status".to_owned(),
                Cell::text(field(Some(row), "status").replace('_', " ")),
            ));
            fields.push((
                "Can apply it alone".to_owned(),
                Cell::text(if skill.trim().is_empty() {
                    String::new()
                } else {
                    who(&skill).join(", ")
                }),
            ));
            fields.push((
                "Written by".to_owned(),
                Cell::text(if field(Some(row), "source") == "ai-suggestion" {
                    "AI suggestion (not approved by a person)"
                } else {
                    "a person"
                }),
            ));
            let uses: Vec<String> = reuses
                .iter()
                .filter(|reuse| field(Some(reuse), "knowhow") == row.id)
                .map(|reuse| {
                    format!(
                        "{} {} ({})",
                        field(Some(reuse), "date"),
                        field(Some(reuse), "name"),
                        field(Some(reuse), "outcome").replace('_', " ")
                    )
                })
                .collect();
            fields.push(("Used again".to_owned(), Cell::text(uses.join("; "))));
            page.detail = Some(DetailPanel {
                title: format!("{} {}", row.id, field(Some(row), "name")),
                fields,
            });
        }

        let thinly: Vec<String> = live
            .iter()
            .filter_map(|row| {
                let missing: Vec<&str> = WANTED
                    .iter()
                    .filter(|(name, _)| field(Some(row), name).trim().is_empty())
                    .map(|(_, label)| *label)
                    .collect();
                (!missing.is_empty()).then(|| format!("{}: {}", row.id, missing.join(", ")))
            })
            .collect();
        if !thinly.is_empty() {
            page.findings.push(Finding {
                title: "Know-how that is thinly written".to_owned(),
                items: thinly,
            });
        }
        let back: Vec<String> = live
            .iter()
            .filter(|row| came_back(row).is_some_and(|count| count > 0))
            .map(|row| format!("{} {}", row.id, field(Some(row), "name")))
            .collect();
        if !back.is_empty() {
            page.findings.push(Finding {
                title: "The problem came back: check the action".to_owned(),
                items: back,
            });
        }
        page.findings.push(Finding {
            title: "How the figures are counted".to_owned(),
            items: vec![
                "Proven: the status is verified action, lesson learned, reusable or under review, and evidence is written.".to_owned(),
                "Who can apply it: people whose latest rating of the skill named is 3 (alone) or 4 (teaches it), from the skills matrix.".to_owned(),
                "Came back: claims of the same defect pattern received after the confirmed date, when the source names a lesson or a claim.".to_owned(),
                "Used again: a record on the page Reuse of know-how names it.".to_owned(),
            ],
        });
        Ok(page)
    }
}
