//! The page `qualification`: its register, and where each piece of equipment or process stands
//! in the sequence DQ, IQ, OQ, PQ, with what happened since that may ask for it to be done
//! again (PRS-000 Section 40.2). Only what the records say: whether to qualify again is
//! decided by a person.

use super::super::*;
use super::field;
use super::operations::table;
use crate::operations_model::MAINTENANCE_TYPE;
use crate::records_model::CALIBRATION_TYPE;
use crate::view_model::{Cell, Finding, Page, TableRow, Tone};

const STAGES: [(&str, &str); 4] = [("dq", "DQ"), ("iq", "IQ"), ("oq", "OQ"), ("pq", "PQ")];

/// The kinds of subject that go through these stages.
const STAGED: [&str; 2] = ["equipment", "process"];

/// The same name, capitals and outer spaces aside.
fn folded(name: &str) -> String {
    name.trim().to_lowercase()
}

/// The date of a record, when it is one.
fn date_of(row: &Row, name: &str) -> Option<String> {
    let said = field(Some(row), name);
    let said = said.trim();
    crate::calendar::parts(said).map(|_| said.to_owned())
}

/// What one subject has: for each stage the latest record of it.
struct Subject {
    name: String,
    /// The first record of it: the row.
    first: String,
    stages: [Option<Row>; 4],
}

impl Subject {
    fn passed(&self, stage: usize) -> Option<String> {
        self.stages[stage]
            .as_ref()
            .filter(|row| field(Some(row), "outcome") == "passed")
            .map(|row| date_of(row, "date").unwrap_or_default())
    }

    /// The day of the latest stage that passed.
    fn last_passed(&self) -> Option<String> {
        (0..STAGES.len())
            .filter_map(|stage| self.passed(stage))
            .filter(|date| !date.is_empty())
            .max()
    }

    /// Stages that passed on a day before the stage they build on.
    fn older(&self) -> Vec<String> {
        (1..STAGES.len())
            .filter_map(|stage| {
                let (before, after) = (self.passed(stage - 1)?, self.passed(stage)?);
                (!before.is_empty() && !after.is_empty() && after < before)
                    .then(|| format!("{} is older than {}", STAGES[stage].1, STAGES[stage - 1].1))
            })
            .collect()
    }

    fn state(&self) -> Cell {
        let failed: Vec<&str> = STAGES
            .iter()
            .enumerate()
            .filter(|(stage, _)| {
                self.stages[*stage]
                    .as_ref()
                    .is_some_and(|row| field(Some(row), "outcome") == "failed")
            })
            .map(|(_, (_, name))| *name)
            .collect();
        let missing: Vec<&str> = STAGES
            .iter()
            .enumerate()
            .filter(|(stage, _)| self.passed(*stage).is_none())
            .map(|(_, (_, name))| *name)
            .collect();
        let older = self.older();
        if !failed.is_empty() {
            Cell::Pill(format!("failed: {}", failed.join(", ")), Tone::Red)
        } else if !missing.is_empty() {
            Cell::Pill(format!("to do: {}", missing.join(", ")), Tone::Orange)
        } else if !older.is_empty() {
            Cell::Pill(older.join("; "), Tone::Orange)
        } else {
            Cell::Pill("qualified".to_owned(), Tone::Green)
        }
    }
}

impl DemoApp {
    pub(super) fn page_qualification(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut page = self.page_register("qualification", select)?;
        let mut all = rows(&self.query_quality("registry.qualification", None, None)?);
        all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let mut subjects: Vec<Subject> = Vec::new();
        for row in &all {
            if !STAGED.contains(&field(Some(row), "kind").as_str())
                || field(Some(row), "status") == "cancelled"
            {
                continue;
            }
            let name = field(Some(row), "name").trim().to_owned();
            let at = match subjects
                .iter()
                .position(|subject| folded(&subject.name) == folded(&name))
            {
                Some(at) => at,
                None => {
                    subjects.push(Subject {
                        name,
                        first: row.id.clone(),
                        stages: [None, None, None, None],
                    });
                    subjects.len() - 1
                }
            };
            let stage = field(Some(row), "stage");
            if let Some(index) = STAGES.iter().position(|(key, _)| *key == stage) {
                // The one with the later day holds; of two of one day the one entered last.
                let newer = subjects[at].stages[index]
                    .as_ref()
                    .is_none_or(|held| date_of(row, "date") >= date_of(held, "date"));
                if newer {
                    subjects[at].stages[index] = Some(row.clone());
                }
            }
        }
        if subjects.is_empty() {
            return Ok(page);
        }
        let since = self.since_qualified(&subjects)?;
        let shown = subjects
            .iter()
            .zip(&since)
            .map(|(subject, since)| {
                let mut cells = vec![Cell::Link(subject.first.clone()), Cell::text(&subject.name)];
                for stage in &subject.stages {
                    cells.push(Cell::text(stage.as_ref().map_or_else(String::new, |row| {
                        let outcome = field(Some(row), "outcome");
                        let date = date_of(row, "date").unwrap_or_default();
                        if outcome == "passed" {
                            date
                        } else {
                            format!("{outcome} {date}").trim().to_owned()
                        }
                    })));
                }
                cells.push(subject.state());
                cells.push(Cell::text(since.join("; ")));
                TableRow {
                    id: subject.first.clone(),
                    cells,
                }
            })
            .collect();
        page.tables.push(table(
            "Where each subject stands",
            &[
                "ID",
                "Subject",
                "DQ",
                "IQ",
                "OQ",
                "PQ",
                "State",
                "Since it last passed",
            ],
            shown,
        ));
        let again: Vec<String> = subjects
            .iter()
            .zip(&since)
            .filter(|(_, since)| !since.is_empty())
            .map(|(subject, since)| format!("{}: {}", subject.name, since.join("; ")))
            .collect();
        if !again.is_empty() {
            page.findings.push(Finding {
                title: "Consider qualifying again".to_owned(),
                items: again,
            });
        }
        page.findings.push(Finding {
            title: "How it is read".to_owned(),
            items: vec![
                "Equipment and processes, by the name of the subject. Of each stage the latest record holds; cancelled ones are not counted.".to_owned(),
                "Since it last passed: corrective maintenance of the machine of that name, a failed calibration of that name, and an implemented change that names it, dated after it. Records without a date are not counted.".to_owned(),
            ],
        });
        Ok(page)
    }

    /// For each subject what happened after it last passed a stage.
    fn since_qualified(&self, subjects: &[Subject]) -> Result<Vec<Vec<String>>, String> {
        let maintenance = rows(&self.query_quality(MAINTENANCE_TYPE, None, None)?);
        let calibrations = rows(&self.query_quality(CALIBRATION_TYPE, None, None)?);
        let changes = rows(&self.query_quality("registry.engineering_change", None, None)?);
        let machines: Vec<(String, String)> = rows(&self.query_assets_where(None)?)
            .into_iter()
            .map(|asset| {
                let name = folded(&field(Some(&asset), "identity_label"));
                (asset.id, name)
            })
            .collect();
        Ok(subjects
            .iter()
            .map(|subject| {
                let Some(passed) = subject.last_passed() else {
                    return Vec::new();
                };
                let name = folded(&subject.name);
                let after = |row: &Row, field_name: &str| {
                    date_of(row, field_name).filter(|date| *date > passed)
                };
                let mut found = Vec::new();
                for row in &maintenance {
                    let of_it = field(Some(row), "kind") == "corrective"
                        && machines.iter().any(|(id, label)| {
                            *id == field(Some(row), "machine") && *label == name
                        });
                    if let Some(date) = after(row, "planned").filter(|_| of_it) {
                        found.push(format!("corrective maintenance {date} ({})", row.id));
                    }
                }
                for row in &calibrations {
                    let of_it = folded(&field(Some(row), "title")) == name
                        && field(Some(row), "result") == "fail";
                    if let Some(date) = after(row, "date").filter(|_| of_it) {
                        found.push(format!("failed calibration {date} ({})", row.id));
                    }
                }
                for row in &changes {
                    let of_it = folded(&field(Some(row), "part")) == name
                        && matches!(
                            field(Some(row), "status").as_str(),
                            "implemented" | "verified"
                        );
                    if let Some(date) = after(row, "due").filter(|_| of_it) {
                        found.push(format!("change due {date} implemented ({})", row.id));
                    }
                }
                found
            })
            .collect())
    }
}
