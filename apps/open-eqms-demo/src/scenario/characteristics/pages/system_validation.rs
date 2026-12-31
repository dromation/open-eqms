//! The page `systemvalidation` (PRS-000 Section 40.1): its register of computerized systems,
//! and what evidence each has against what its risk asks for. What is asked for is the
//! program's own reading of a risk-based approach, stated on the page; whether a system is
//! validated is decided by a person.

use super::super::*;
use super::field;
use super::operations::table;
use crate::view_model::{Cell, Finding, Page, TableRow, Tone};

/// The kinds of record that are a test of a system.
const SCRIPTED: &str = "scripted_testing";
const UNSCRIPTED: &str = "unscripted_testing";
const SUPPLIER: &str = "supplier_assessment";

/// One thing asked of a system: its name, and the activities any of which gives it.
type Asked = (&'static str, &'static [&'static str]);

/// What a system of this risk is asked for; nothing when the risk is not rated.
fn asked_of(risk: &str, records: bool, signatures: bool) -> Option<Vec<Asked>> {
    let testing: Asked = match risk {
        "low" => ("testing", &[SCRIPTED, UNSCRIPTED, SUPPLIER]),
        "medium" => ("testing", &[SCRIPTED, UNSCRIPTED]),
        "high" => ("scripted testing", &[SCRIPTED]),
        _ => return None,
    };
    let mut asked: Vec<Asked> = vec![
        ("requirements", &["requirements"]),
        ("risk assessment", &["risk_assessment"]),
        testing,
    ];
    if risk == "high" {
        asked.push(("release approval", &["release_approval"]));
    }
    if records {
        asked.push(("audit trail and access", &["audit_trail_and_access"]));
        asked.push(("restore test", &["restore_test"]));
    }
    if signatures {
        asked.push(("signature check", &["signature_check"]));
    }
    Some(asked)
}

fn folded(said: &str) -> String {
    said.trim().to_lowercase()
}

fn date_of(row: &Row, name: &str) -> Option<String> {
    let said = field(Some(row), name);
    let said = said.trim();
    crate::calendar::parts(said).map(|_| said.to_owned())
}

/// What the records say of one system.
struct Standing {
    failed: Vec<String>,
    missing: Vec<&'static str>,
    since: Vec<String>,
    tested: Option<String>,
    review_overdue: bool,
}

/// `records` are the assurance records of this system, the oldest entry first.
fn standing(
    system: &Row,
    records: &[&Row],
    changes: &[Row],
    asked: &[Asked],
    today: &str,
) -> Standing {
    // Of each activity the record of the latest day holds; of two of one day the last entered.
    let mut latest: BTreeMap<String, &Row> = BTreeMap::new();
    for row in records {
        let activity = field(Some(row), "activity");
        let newer = latest
            .get(&activity)
            .is_none_or(|held| date_of(row, "date") >= date_of(held, "date"));
        if newer {
            latest.insert(activity, row);
        }
    }
    let version = folded(&field(Some(system), "version"));
    let other_version = |row: &Row| {
        let tested = folded(&field(Some(row), "version"));
        !version.is_empty() && !tested.is_empty() && tested != version
    };
    let is_test = |activity: &str| [SCRIPTED, UNSCRIPTED, SUPPLIER].contains(&activity);
    let mut since = Vec::new();
    let failed = latest
        .iter()
        .filter(|(activity, row)| {
            activity.as_str() != "change" && field(Some(row), "outcome") == "failed"
        })
        .map(|(activity, _)| activity.replace('_', " "))
        .collect();
    let missing = asked
        .iter()
        .filter(|(_, any)| {
            !any.iter().any(|activity| {
                latest.get(*activity).is_some_and(|row| {
                    field(Some(row), "outcome") == "passed"
                        && !(is_test(activity) && other_version(row))
                })
            })
        })
        .map(|(name, _)| *name)
        .collect();
    let passed_tests = || {
        latest
            .iter()
            .filter(|(activity, row)| is_test(activity) && field(Some(row), "outcome") == "passed")
            .map(|(_, row)| *row)
    };
    if passed_tests().next().is_some() && passed_tests().all(other_version) {
        since.push(format!(
            "version {} is not tested",
            field(Some(system), "version").trim()
        ));
    }
    let tested = passed_tests().filter_map(|row| date_of(row, "date")).max();
    if let Some(tested) = &tested {
        let after = |date: &Option<String>| date.as_ref().is_some_and(|date| date > tested);
        for row in records
            .iter()
            .filter(|row| field(Some(row), "activity") == "change")
        {
            let date = date_of(row, "date");
            if after(&date) {
                since.push(format!("change {} ({})", date.unwrap_or_default(), row.id));
            }
        }
        let name = folded(&field(Some(system), "name"));
        for row in changes {
            let of_it = folded(&field(Some(row), "part")) == name
                && matches!(
                    field(Some(row), "status").as_str(),
                    "implemented" | "verified"
                );
            let date = date_of(row, "due");
            if of_it && after(&date) {
                since.push(format!(
                    "change due {} implemented ({})",
                    date.unwrap_or_default(),
                    row.id
                ));
            }
        }
    }
    let review_overdue = date_of(system, "next").is_some_and(|next| next.as_str() < today);
    Standing {
        failed,
        missing,
        since,
        tested,
        review_overdue,
    }
}

impl Standing {
    fn state(&self) -> Cell {
        if !self.failed.is_empty() {
            Cell::Pill(format!("failed: {}", self.failed.join(", ")), Tone::Red)
        } else if !self.missing.is_empty() {
            Cell::Pill(format!("to do: {}", self.missing.join(", ")), Tone::Orange)
        } else if !self.since.is_empty() {
            Cell::Pill("changed since tested".to_owned(), Tone::Orange)
        } else if self.review_overdue {
            Cell::Pill("review overdue".to_owned(), Tone::Orange)
        } else {
            Cell::Pill("evidence complete".to_owned(), Tone::Green)
        }
    }
}

impl DemoApp {
    pub(super) fn page_system_validation(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut page = self.page_register("systemvalidation", select)?;
        let mut systems = rows(&self.query_quality("registry.computerized_system", None, None)?);
        if systems.is_empty() {
            return Ok(page);
        }
        systems.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let mut records = rows(&self.query_quality("registry.system_assurance", None, None)?);
        records.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let changes = rows(&self.query_quality("registry.engineering_change", None, None)?);
        let today = self.today();

        let mut shown = Vec::new();
        let (mut unrated, mut overdue, mut models) = (Vec::new(), Vec::new(), Vec::new());
        for system in &systems {
            let name = field(Some(system), "name");
            let risk = field(Some(system), "risk");
            let retired = field(Some(system), "status") == "retired";
            let of_it: Vec<&Row> = records
                .iter()
                .filter(|row| field(Some(row), "system") == system.id)
                .collect();
            let yes = |property: &str| field(Some(system), property) == "yes";
            let asked = asked_of(
                &risk,
                yes("electronic_records"),
                yes("electronic_signatures"),
            );
            let found = standing(
                system,
                &of_it,
                &changes,
                asked.as_deref().unwrap_or_default(),
                &today,
            );
            let state = if retired {
                Cell::Pill("retired".to_owned(), Tone::Blue)
            } else if asked.is_none() {
                unrated.push(name.clone());
                Cell::Pill("risk not rated".to_owned(), Tone::Orange)
            } else {
                if found.review_overdue {
                    overdue.push(format!("{name}: due {}", field(Some(system), "next")));
                }
                found.state()
            };
            if !retired && risk == "high" && field(Some(system), "ai") == "generative_or_learning" {
                models.push(name.clone());
            }
            shown.push(TableRow {
                id: system.id.clone(),
                cells: vec![
                    Cell::Link(system.id.clone()),
                    Cell::text(&name),
                    Cell::text(risk.replace('_', " ")),
                    state,
                    Cell::text(found.tested.clone().unwrap_or_default()),
                    Cell::text(found.since.join("; ")),
                    Cell::text(field(Some(system), "next")),
                ],
            });
        }
        page.tables.push(table(
            "Evidence of each system",
            &[
                "ID",
                "System",
                "Risk",
                "State",
                "Last tested",
                "Since then",
                "Next review",
            ],
            shown,
        ));
        for (title, items) in [
            ("Risk not rated: nothing is asked until it is", unrated),
            ("Periodic review overdue", overdue),
            (
                "High impact with generative or learning AI: check EU GMP Annex 22",
                models,
            ),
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
                "Asked of every rated system: requirements, risk assessment and testing. Low impact: scripted or unscripted testing, or a supplier assessment. Medium: scripted or unscripted testing. High: scripted testing and a release approval.".to_owned(),
                "With electronic records also audit trail and access, and a restore test; with electronic signatures a signature check. Of each activity the latest record holds.".to_owned(),
                "A test of another version than the one in use does not count. This is the program's own reading of a risk-based approach, not the text of a regulation: your quality function decides what is enough.".to_owned(),
                "The draft of EU GMP Annex 22 (July 2025, beside the revised Annex 11) keeps generative and dynamic AI models out of critical GMP use; check the text in force.".to_owned(),
            ],
        });
        Ok(page)
    }
}
