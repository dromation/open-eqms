//! Work instructions and trainings (demo content): what Quality hands to the people doing
//! the work, kept in step with the FMEA and the Control Plan without anyone writing it
//! twice.
//!
//! The text of a part's work instruction is derived from what is recorded for it: the
//! characteristics, what can go wrong, what prevents it, how it is checked and what to do
//! when a check fails. Ratings are left out. `issue-instruction` keeps that text as the
//! next revision. When the records change, the derived text no longer equals the issued
//! one, so the instruction shows as out of date without anyone marking it. A training is
//! recorded against one revision; whoever was trained on an earlier one only is listed as
//! needing training again.
//!
//! Approving or signing a revision is not part of the demo.

use super::fmea::is_calendar_date;
use super::*;
use crate::asset_model::ASSET_OBJECT_TYPE_NAME;
use crate::fmea_model::{FAILURE_CAUSE_TYPE, FAILURE_MODE_TYPE};
use crate::instruction_model::{INSTRUCTION_TYPE, MAX_INSTRUCTION_LENGTH, TRAINING_TYPE};
use crate::quality_model::CONTROL_TYPE;
use std::fmt::Write;

/// Where the work instruction of one part or process stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Document {
    /// No check and no prevention is recorded, and nothing was issued.
    Nothing,
    NotIssued,
    OutOfDate,
    Current,
}

/// The paperwork of one part or process.
pub(super) struct Paper {
    pub(super) subject: Row,
    /// What the instruction would say now; `None` without any check or prevention.
    pub(super) draft: Option<String>,
    /// The latest issued revision, the one in force.
    pub(super) issued: Option<Row>,
    /// The trainings on the revision in force.
    pub(super) trained: Vec<Row>,
    /// Who was trained on an earlier revision but not on the one in force.
    pub(super) retrain: BTreeSet<String>,
}

impl Paper {
    pub(super) fn state(&self) -> Document {
        match (&self.draft, &self.issued) {
            (None, None) => Document::Nothing,
            (Some(_), None) => Document::NotIssued,
            (draft, Some(issued)) if *draft == issued.text("content") => Document::Current,
            _ => Document::OutOfDate,
        }
    }

    pub(super) fn name(&self) -> String {
        self.subject.text("name").unwrap_or_default()
    }

    pub(super) fn revision(&self) -> Option<u32> {
        Some(self.issued.as_ref()?.number("revision").unwrap_or(0.0) as u32)
    }

    pub(super) fn state_text(&self) -> String {
        let revision = self.revision().unwrap_or(0);
        match self.state() {
            Document::Nothing => "nothing to instruct yet".to_owned(),
            Document::NotIssued => "not issued".to_owned(),
            Document::OutOfDate => format!("revision {revision}, out of date"),
            Document::Current => format!("revision {revision}, current"),
        }
    }

    pub(super) fn trained_names(&self) -> Vec<String> {
        self.trained
            .iter()
            .filter_map(|training| training.text("person"))
            .collect()
    }

    /// Someone still has to be trained on the revision in force.
    pub(super) fn needs_training(&self) -> bool {
        self.issued.is_some() && (self.trained.is_empty() || !self.retrain.is_empty())
    }
}

fn joined(names: impl IntoIterator<Item = String>) -> String {
    let text = names.into_iter().collect::<Vec<_>>().join(", ");
    if text.is_empty() {
        "-".to_owned()
    } else {
        text
    }
}

/// Texts in the order first seen, each once.
fn distinct(texts: impl Iterator<Item = String>) -> Vec<String> {
    let mut seen = Vec::new();
    for text in texts {
        if !seen.contains(&text) {
            seen.push(text);
        }
    }
    seen
}

impl DemoApp {
    /// The paperwork of every part or process that has an active characteristic or an
    /// issued instruction, ordered by name.
    pub(super) fn papers(&self) -> Result<Vec<Paper>, String> {
        let all = |type_name: &str, predicate: Option<Predicate>| {
            self.query_quality(type_name, None, predicate)
                .map(|result| rows(&result))
        };
        let group = |rows: Vec<Row>, name: &str| {
            let mut grouped = BTreeMap::<String, Vec<Row>>::new();
            for row in rows {
                if let Some(owner) = row.text(name) {
                    grouped.entry(owner).or_default().push(row);
                }
            }
            grouped
        };
        let active = Predicate::Not(Box::new(Predicate::Exists {
            field: "ended_at".to_owned(),
        }));
        let characteristics = all(CHARACTERISTIC_TYPE, None)?
            .into_iter()
            .map(|row| (row.id.clone(), row))
            .collect::<BTreeMap<_, _>>();
        let assignments = group(all(ASSIGNMENT_TYPE, Some(active))?, "subject");
        let controls = group(all(CONTROL_TYPE, None)?, "assignment");
        let modes = group(all(FAILURE_MODE_TYPE, None)?, "assignment");
        let causes = group(all(FAILURE_CAUSE_TYPE, None)?, "failure_mode");
        let mut instructions = group(all(INSTRUCTION_TYPE, None)?, "subject");
        let trainings = group(all(TRAINING_TYPE, None)?, "instruction");

        let mut subjects = all(SUBJECT_TYPE, None)?;
        subjects.sort_by_key(|subject| (subject.text("name"), subject.id.clone()));
        let mut papers = Vec::new();
        for subject in subjects {
            let own = assignments
                .get(&subject.id)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let mut revisions = instructions.remove(&subject.id).unwrap_or_default();
            if own.is_empty() && revisions.is_empty() {
                continue;
            }
            revisions.sort_by_key(|row| row.number("revision").unwrap_or(0.0) as u32);
            let issued = revisions.pop();
            let trained = issued
                .as_ref()
                .and_then(|row| trainings.get(&row.id).cloned())
                .unwrap_or_default();
            let mut retrain = revisions
                .iter()
                .filter_map(|row| trainings.get(&row.id))
                .flatten()
                .filter_map(|training| training.text("person"))
                .collect::<BTreeSet<_>>();
            for training in &trained {
                retrain.remove(&training.text("person").unwrap_or_default());
            }
            let draft =
                self.instruction_text(&subject, own, &characteristics, &controls, &modes, &causes)?;
            papers.push(Paper {
                subject,
                draft,
                issued,
                trained,
                retrain,
            });
        }
        Ok(papers)
    }

    /// What the work instruction of a part says, from what is recorded for it now.
    fn instruction_text(
        &self,
        subject: &Row,
        assignments: &[Row],
        characteristics: &BTreeMap<String, Row>,
        controls: &BTreeMap<String, Vec<Row>>,
        modes: &BTreeMap<String, Vec<Row>>,
        causes: &BTreeMap<String, Vec<Row>>,
    ) -> Result<Option<String>, String> {
        let list = |map: &'_ BTreeMap<String, Vec<Row>>, key: &str| -> Vec<Row> {
            map.get(key).cloned().unwrap_or_default()
        };
        let mut text = format!(
            "Work instruction: {}",
            subject.text("name").unwrap_or_default()
        );
        let mut says_something = false;
        for (number, assignment) in assignments.iter().enumerate() {
            let characteristic =
                characteristics.get(&assignment.text("characteristic").unwrap_or_default());
            let name = characteristic
                .and_then(|row| row.text("name"))
                .unwrap_or_default();
            let class = characteristic
                .and_then(|row| row.text("significance"))
                .filter(|class| class != "none")
                .map(|class| format!(" [{class}]"))
                .unwrap_or_default();
            let _ = write!(text, "\n\n{}. {name}{class}", number + 1);
            if let Some(requirement) = assignment.text("requirement") {
                let _ = write!(text, "\n   Must be: {requirement}");
            }
            let own_modes = list(modes, &assignment.id);
            let watch = distinct(own_modes.iter().filter_map(|mode| mode.text("mode")));
            if !watch.is_empty() {
                let _ = write!(text, "\n   Watch for: {}", watch.join("; "));
            }
            let prevention = distinct(
                own_modes
                    .iter()
                    .flat_map(|mode| list(causes, &mode.id))
                    .filter_map(|cause| cause.text("prevention")),
            );
            if !prevention.is_empty() {
                says_something = true;
                text.push_str("\n   Prevent:");
                for measure in prevention {
                    let _ = write!(text, "\n     - {measure}");
                }
            }
            let own_controls = list(controls, &assignment.id);
            if own_controls.is_empty() {
                text.push_str("\n   Check: none defined");
                continue;
            }
            says_something = true;
            text.push_str("\n   Check:");
            for control in own_controls {
                let value = |name: &str| control.text(name).unwrap_or_default();
                let _ = write!(
                    text,
                    "\n     - {} ({}), sample {}, {}",
                    value("technique"),
                    value("method").replace('_', " "),
                    value("sample_size"),
                    value("frequency")
                );
                if let Some(gauge) = control.text("gauge") {
                    let equipment = self
                        .fetch_object(ASSET_OBJECT_TYPE_NAME, &gauge)?
                        .text("identity_label")
                        .unwrap_or_default();
                    let _ = write!(text, "\n       With: {equipment} ({gauge})");
                }
                let _ = write!(text, "\n       If not OK: {}", value("reaction"));
            }
        }
        Ok(says_something.then_some(text))
    }

    /// The paperwork of one part or process.
    fn paper(&self, subject_id: &str) -> Result<Paper, String> {
        self.fetch_quality(SUBJECT_TYPE, subject_id)?;
        self.papers()?
            .into_iter()
            .find(|paper| paper.subject.id == subject_id)
            .ok_or_else(|| format!("{subject_id} has nothing to instruct yet"))
    }

    pub(in crate::scenario) fn issue_instruction_inner(
        &mut self,
        subject_id: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let paper = self.paper(subject_id)?;
        let name = paper.name();
        let Some(draft) = paper.draft.clone() else {
            return Err(format!(
                "{name} has nothing to instruct yet: record a check or a prevention first"
            ));
        };
        if paper.state() == Document::Current {
            return Err(format!(
                "revision {} of {name} is already current; nothing changes",
                paper.revision().unwrap_or(0)
            ));
        }
        if draft.len() > MAX_INSTRUCTION_LENGTH {
            return Err(format!(
                "the instruction of {name} is {} characters long; one revision holds {MAX_INSTRUCTION_LENGTH}",
                draft.len()
            ));
        }
        let revision = paper.revision().unwrap_or(0) + 1;
        let id = self.create_quality_object(
            INSTRUCTION_TYPE,
            BTreeMap::from([
                ("subject".to_owned(), reference_value(subject_id)),
                (
                    "revision".to_owned(),
                    PropertyValue::Number(f64::from(revision)),
                ),
                ("content".to_owned(), text_value(&draft)),
            ]),
            BTreeSet::new(),
            format!("work instruction of {name}, revision {revision}"),
        )?;
        let mut report = format!(
            "created {INSTRUCTION_TYPE} {id}: work instruction of {name}, revision {revision}"
        );
        let again = self.paper(subject_id)?.retrain;
        if !again.is_empty() {
            let _ = write!(report, "\ntrain again: {}", joined(again));
        }
        Ok(report)
    }

    pub(in crate::scenario) fn record_training_inner(
        &mut self,
        instruction_id: &str,
        person: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let person = person.trim();
        if person.is_empty() {
            return Err("the name of the person trained must not be empty".to_owned());
        }
        let options = options(args, &["date", "trainer"])?;
        let date = options.get("date").ok_or("--date is required")?;
        if !is_calendar_date(date) {
            return Err(format!("--date must be a date YYYY-MM-DD, got {date}"));
        }
        let instruction = self.fetch_quality(INSTRUCTION_TYPE, instruction_id)?;
        let paper = self.paper(&instruction.text("subject").unwrap_or_default())?;
        let in_force = paper.issued.as_ref().map(|row| row.id.clone());
        if in_force.as_deref() != Some(instruction_id) {
            return Err(format!(
                "{instruction_id} is revision {}; revision {} ({}) is the one in force",
                instruction.number("revision").unwrap_or(0.0) as u32,
                paper.revision().unwrap_or(0),
                in_force.unwrap_or_default()
            ));
        }
        let name = paper.name();
        let revision = paper.revision().unwrap_or(0);
        if paper.trained_names().iter().any(|known| known == person) {
            return Err(format!(
                "{person} is already recorded as trained on revision {revision} of {name}"
            ));
        }
        let mut properties = BTreeMap::from([
            ("instruction".to_owned(), reference_value(instruction_id)),
            ("person".to_owned(), text_value(person)),
            ("trained_on".to_owned(), text_value(date)),
        ]);
        if let Some(trainer) = options.get("trainer") {
            properties.insert("trainer".to_owned(), text_value(trainer));
        }
        let id = self.create_quality_object(
            TRAINING_TYPE,
            properties,
            BTreeSet::new(),
            format!("{person} trained on {name}, revision {revision}, {date}"),
        )?;
        Ok(format!(
            "created {TRAINING_TYPE} {id}: {person} trained on {name}, revision {revision}, {date}"
        ))
    }

    /// The work instructions as text: the list without an id, one part with it.
    pub fn show_instruction(&mut self, subject_id: Option<&str>) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let mut output = String::new();
        let Some(subject_id) = subject_id else {
            output.push_str("Work instructions\n");
            let papers = self.papers()?;
            if papers.is_empty() {
                output.push_str("  none\n");
            }
            for paper in papers {
                let _ = writeln!(
                    output,
                    "  {} {}: {}; trained: {}; to train again: {}",
                    paper.subject.id,
                    paper.name(),
                    paper.state_text(),
                    joined(paper.trained_names()),
                    joined(paper.retrain.clone())
                );
            }
            return Ok(output);
        };
        let paper = self.paper(subject_id)?;
        let _ = writeln!(output, "{}: {}", paper.name(), paper.state_text());
        match (&paper.issued, &paper.draft) {
            (Some(issued), draft) => {
                let _ = writeln!(
                    output,
                    "\n{}\n\nTrained on this revision: {}\nTo train again: {}",
                    issued.text("content").unwrap_or_default(),
                    joined(paper.trained.iter().map(|training| {
                        format!(
                            "{} ({})",
                            training.text("person").unwrap_or_default(),
                            training.text("trained_on").unwrap_or_default()
                        )
                    })),
                    joined(paper.retrain.clone())
                );
                if paper.state() == Document::OutOfDate {
                    let _ = writeln!(
                        output,
                        "\nWhat it would say now:\n\n{}",
                        draft
                            .as_deref()
                            .unwrap_or("nothing: no check or prevention is left")
                    );
                }
            }
            (None, Some(draft)) => {
                let _ = writeln!(output, "\nDraft, not issued:\n\n{draft}");
            }
            (None, None) => {}
        }
        Ok(output)
    }
}
