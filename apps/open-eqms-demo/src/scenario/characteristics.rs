//! Demo application commands for the SPEC-008 characteristics model.
//!
//! Characteristics, structure levels, subjects, assignments, values and dependencies
//! are ordinary Objects (see `quality_model`). Every read goes through the Query
//! Engine; every change is audited with an Event and a Transaction.

use std::collections::BTreeMap;

use super::*;
use crate::measurement_query_adapter::recorded_values;
use crate::quality_model::{
    quality_type_ref, recorded_event_type_ref, ASSIGNMENT_TYPE, BASES, CHARACTERISTIC_TYPE,
    DEPENDENCY_KINDS, DEPENDENCY_TYPE, DOMAINS, EFFECT_DIRECTIONS, EVIDENCE_STATUSES, KINDS,
    LARGEST_SAMPLE_SIZE, LEVEL_TYPE, LONGEST_SAMPLE, PART_OF, ROLES, SIGNIFICANCES, SUBJECT_TYPE,
    VALUE_SPACES, WRONG_VALUE_TYPE,
};
use crate::query_adapter::{ObjectRuntimeQuerySource, ReifiedEdges, META_OBJECT_ID};
use open_eqms_object_runtime::types::{ObjectTypeRef, Relation};
use open_eqms_query_engine::{TraversalDirection, TraversalPosition, TraversalSpec};

mod activity;
mod break_even;
mod catalog;
mod claim_notices;
mod claims;
mod container;
mod control_plan;
mod customers;
mod department_docs;
mod design;
mod easy;
mod easy_areas;
mod eight_d;
mod evidence;
mod fmea;
mod fmea_extra;
mod form_control;
mod instructions;
mod kpi;
mod lots;
mod measurement_reports;
mod measuring;
mod medical_file;
mod meetings;
mod msa;
mod operations;
mod outgoing;
mod page_forms;
mod pages;
mod part_scope;
mod pickers;
mod ppap;
mod ppap_package;
mod project;
mod project_documents;
mod records;
mod registers;
mod reports;
mod sending;
pub use sending::{recipient_form, Sent};
pub(crate) use sending::{Hidden, AI_CLEARANCE, MARK_TYPE, RECIPIENTS};
mod strategy;
mod supplier_package;
mod validation;
mod workspace;

const QUALITY_SOURCE: &str = "object-runtime.quality";
const MAX_TRAVERSAL_DEPTH: usize = 64;
const DEFAULT_IMPACT_DEPTH: usize = 5;

/// What the demo remembers about an Object it created in the characteristics model.
pub(super) struct QualityObject {
    pub type_name: String,
    pub creation_transaction: TransactionId,
}

#[derive(Clone)]
struct Row {
    id: String,
    fields: BTreeMap<String, PropertyValue>,
    version: Option<Version>,
    traversal: Option<TraversalPosition>,
}

impl Row {
    fn text(&self, name: &str) -> Option<String> {
        match self.fields.get(name)? {
            PropertyValue::Text { value, .. }
            | PropertyValue::EnumValue(value)
            | PropertyValue::DateTime(value) => Some(value.clone()),
            PropertyValue::Number(number) => Some(number.to_string()),
            PropertyValue::Reference(id) => Some(id.as_str().to_owned()),
            _ => None,
        }
    }

    fn number(&self, name: &str) -> Option<f64> {
        match self.fields.get(name)? {
            PropertyValue::Number(number) => Some(*number),
            _ => None,
        }
    }
}

fn rows(result: &QueryResult) -> Vec<Row> {
    let mut rows: Vec<Row> = result
        .items
        .iter()
        .map(|item| Row {
            id: item
                .provenance
                .source_record_ids
                .iter()
                .next()
                .cloned()
                .unwrap_or_default(),
            fields: item.fields.clone(),
            version: item.provenance.source_version,
            traversal: item.traversal.clone(),
        })
        .collect();
    // Oldest first, which "the latest of them" relies on; a traversal has its own order.
    if rows.iter().all(|row| row.traversal.is_none()) {
        rows.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
    }
    rows
}

fn text_value(value: &str) -> PropertyValue {
    PropertyValue::Text {
        value: value.to_owned(),
        language: Some("en".to_owned()),
    }
}

fn reference_value(id: &str) -> PropertyValue {
    PropertyValue::Reference(ObjectId::new(id))
}

fn equals(field: &str, value: PropertyValue) -> Predicate {
    Predicate::Equals {
        field: field.to_owned(),
        value,
    }
}

fn by_id(id: &str) -> Predicate {
    equals(META_OBJECT_ID, reference_value(id))
}

/// Parses `--name=value` arguments, rejecting names that are not in `allowed`.
fn options(args: &[String], allowed: &[&str]) -> Result<BTreeMap<String, String>, String> {
    let mut parsed = BTreeMap::new();
    for arg in args {
        let Some((name, value)) = arg.strip_prefix("--").and_then(|arg| arg.split_once('=')) else {
            return Err(format!("invalid argument: {arg} (expected --name=value)"));
        };
        if !allowed.contains(&name) {
            return Err(format!(
                "unknown option --{name}; allowed: {}",
                allowed.join(", ")
            ));
        }
        if value.is_empty() {
            return Err(format!("option --{name} must not be empty"));
        }
        parsed.insert(name.to_owned(), value.to_owned());
    }
    Ok(parsed)
}

fn choose(
    options: &BTreeMap<String, String>,
    name: &str,
    allowed: &[&str],
    default: Option<&str>,
) -> Result<Option<String>, String> {
    let value = match options.get(name) {
        Some(value) => value.as_str(),
        None => match default {
            Some(default) => default,
            None => return Ok(None),
        },
    };
    if allowed.contains(&value) {
        Ok(Some(value.to_owned()))
    } else {
        Err(format!(
            "--{name}={value} is not allowed; allowed: {}",
            allowed.join(", ")
        ))
    }
}

fn required_choice(
    options: &BTreeMap<String, String>,
    name: &str,
    allowed: &[&str],
) -> Result<String, String> {
    choose(options, name, allowed, None)?
        .ok_or_else(|| format!("--{name} is required; allowed: {}", allowed.join(", ")))
}

impl DemoApp {
    /// Defines one structure level. Levels are data: an organization defines its own.
    pub(super) fn define_level_inner(&mut self, name: &str, rank: &str) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let rank = rank
            .parse::<f64>()
            .ok()
            .filter(|rank| rank.is_finite())
            .ok_or_else(|| format!("rank must be a number, got {rank}"))?;
        if !rows(&self.query_quality(LEVEL_TYPE, None, Some(equals("name", text_value(name))))?)
            .is_empty()
        {
            return Err(format!("structure level {name} already exists"));
        }
        let id = self.create_quality_object(
            LEVEL_TYPE,
            BTreeMap::from([
                ("name".to_owned(), text_value(name)),
                ("rank".to_owned(), PropertyValue::Number(rank)),
            ]),
            BTreeSet::new(),
            format!("structure level {name} (rank {rank})"),
        )?;
        Ok(format!("created {LEVEL_TYPE} {id}: {name}"))
    }

    pub(super) fn add_subject_inner(
        &mut self,
        name: &str,
        level_name: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["parent"])?;
        let levels = rows(&self.query_quality(
            LEVEL_TYPE,
            None,
            Some(equals("name", text_value(level_name))),
        )?);
        let Some(level) = levels.first() else {
            return Err(format!(
                "unknown structure level {level_name}; define it with define-level"
            ));
        };
        let mut relations = BTreeSet::new();
        if let Some(parent) = options.get("parent") {
            self.fetch_quality(SUBJECT_TYPE, parent)?;
            relations.insert(Relation::new(PART_OF, ObjectId::new(parent)));
        }
        let id = self.create_quality_object(
            SUBJECT_TYPE,
            BTreeMap::from([
                ("name".to_owned(), text_value(name)),
                ("level".to_owned(), reference_value(&level.id)),
            ]),
            relations,
            format!("subject {name} at level {level_name}"),
        )?;
        Ok(format!(
            "created {SUBJECT_TYPE} {id}: {name} ({level_name})"
        ))
    }

    pub(super) fn define_characteristic_inner(
        &mut self,
        name: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &["kind", "domain", "significance", "value-space", "unit"],
        )?;
        let kind = required_choice(&options, "kind", &KINDS)?;
        let value_space = required_choice(&options, "value-space", &VALUE_SPACES)?;
        let mut properties = BTreeMap::from([
            ("name".to_owned(), text_value(name)),
            ("kind".to_owned(), PropertyValue::EnumValue(kind.clone())),
            (
                "value_space".to_owned(),
                PropertyValue::EnumValue(value_space),
            ),
        ]);
        if let Some(domain) = choose(&options, "domain", &DOMAINS, None)? {
            properties.insert("domain".to_owned(), PropertyValue::EnumValue(domain));
        }
        if let Some(significance) = choose(&options, "significance", &SIGNIFICANCES, None)? {
            properties.insert(
                "significance".to_owned(),
                PropertyValue::EnumValue(significance),
            );
        }
        if let Some(unit) = options.get("unit") {
            properties.insert("unit".to_owned(), text_value(unit));
        }
        let id = self.create_quality_object(
            CHARACTERISTIC_TYPE,
            properties,
            BTreeSet::new(),
            format!("characteristic {name} ({kind})"),
        )?;
        Ok(format!("created {CHARACTERISTIC_TYPE} {id}: {name}"))
    }

    pub(super) fn assign_characteristic_inner(
        &mut self,
        characteristic_id: &str,
        subject_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["role", "requirement", "table"])?;
        let role = choose(&options, "role", &ROLES, Some("required"))?
            .unwrap_or_else(|| "required".to_owned());
        let characteristic = self.fetch_quality(CHARACTERISTIC_TYPE, characteristic_id)?;
        let subject = self.fetch_quality(SUBJECT_TYPE, subject_id)?;
        let existing = rows(&self.query_quality(
            ASSIGNMENT_TYPE,
            None,
            Some(Predicate::And(vec![
                equals("characteristic", reference_value(characteristic_id)),
                equals("subject", reference_value(subject_id)),
                equals("role", PropertyValue::EnumValue(role.clone())),
                Predicate::Not(Box::new(Predicate::Exists {
                    field: "ended_at".to_owned(),
                })),
            ])),
        )?);
        if let Some(duplicate) = existing.first() {
            return Err(format!(
                "{characteristic_id} is already assigned to {subject_id} as {role} ({})",
                duplicate.id
            ));
        }

        // The characteristic's version is pinned, so a later change to the
        // definition never silently reinterprets this assignment (SPEC-008 5.1).
        let pinned = characteristic.version.map(Version::value).unwrap_or(1) as f64;
        let mut properties = BTreeMap::from([
            (
                "characteristic".to_owned(),
                reference_value(characteristic_id),
            ),
            ("subject".to_owned(), reference_value(subject_id)),
            ("role".to_owned(), PropertyValue::EnumValue(role.clone())),
            (
                "definition_version".to_owned(),
                PropertyValue::Number(pinned),
            ),
        ]);
        let mut about_limits = String::new();
        let table = options
            .get("table")
            .filter(|table| !table.trim().is_empty());
        if table.is_some() && !options.contains_key("requirement") {
            return Err("with --table give the size in --requirement".to_owned());
        }
        if let Some(requirement) = options.get("requirement") {
            let (requirement, said) =
                self.with_tolerance(requirement, table.map(String::as_str))?;
            about_limits = said;
            properties.insert("requirement".to_owned(), text_value(&requirement));
        }
        let characteristic_name = characteristic.text("name").unwrap_or_default();
        let subject_name = subject.text("name").unwrap_or_default();
        let id = self.create_quality_object(
            ASSIGNMENT_TYPE,
            properties,
            BTreeSet::new(),
            format!("{characteristic_name} assigned to {subject_name} as {role}"),
        )?;
        Ok(format!(
            "created {ASSIGNMENT_TYPE} {id}: {characteristic_name} @ {subject_name} ({role}, definition v{pinned}){about_limits}"
        ))
    }

    /// Records the current value of an assignment together with its basis.
    ///
    /// A value without a basis is invalid, and a subjective (`assessed`) value must name
    /// its scale, its assessor and a rationale (SPEC-008 Section 5).
    pub(super) fn record_value_inner(
        &mut self,
        assignment_id: &str,
        value: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "basis",
                "reference",
                "assessor",
                "rationale",
                "gauge",
                "date",
                "sample",
                "of",
            ],
        )?;
        // For a count (defective units, defects): the number of units it was counted in.
        let of = match options.get("of").map(|of| of.trim()) {
            None | Some("") => None,
            Some(of) => Some(
                of.parse::<u32>()
                    .ok()
                    .filter(|of| (1..=LARGEST_SAMPLE_SIZE).contains(of))
                    .ok_or_else(|| {
                        format!(
                            "--of must be a whole number from 1 to {LARGEST_SAMPLE_SIZE}, got {of}"
                        )
                    })?,
            ),
        };
        // Which part, batch or order was measured: what has to be found again if the gauge
        // or the value turns out to be wrong.
        let sample = match options.get("sample").map(|sample| sample.trim()) {
            Some(sample) if sample.chars().count() > LONGEST_SAMPLE => {
                return Err(format!(
                    "--sample names a part or batch in at most {LONGEST_SAMPLE} characters"
                ));
            }
            sample => sample
                .filter(|sample| !sample.is_empty())
                .map(str::to_owned),
        };
        // A value read from a gauge is a measured one, and the gauge is what it was
        // measured with.
        let gauge = match options.get("gauge") {
            Some(id) => Some((id.clone(), self.check_gauge(id)?)),
            None => None,
        };
        let basis = if gauge.is_some() && !options.contains_key("basis") {
            "measured".to_owned()
        } else {
            required_choice(&options, "basis", &BASES)?
        };
        if gauge.is_some() && basis != "measured" {
            return Err("only a measured value is read from a gauge".to_owned());
        }
        let date = match options.get("date") {
            Some(date) if !fmea::is_calendar_date(date) => {
                return Err(format!("{date} is not a day: write it as YYYY-MM-DD"));
            }
            date => date.cloned(),
        };
        let label = gauge
            .as_ref()
            .and_then(|(_, asset)| asset.text("identity_label"));
        let reference = options.get("reference").or(label.as_ref());
        let reference_label = match basis.as_str() {
            "measured" => "method",
            "calculated" => "calculation or input assignments",
            "declared" => "source",
            "simulated" => "model",
            "inherited" => "parent assignment",
            _ => "scale",
        };
        let Some(reference) = reference else {
            return Err(format!(
                "a {basis} value needs --reference=<{reference_label}>"
            ));
        };
        if basis == "assessed" {
            for required in ["assessor", "rationale"] {
                if !options.contains_key(required) {
                    return Err(format!(
                        "an assessed (subjective) value needs --reference=<scale>, --assessor and --rationale; --{required} is missing"
                    ));
                }
            }
        } else if options.contains_key("assessor") || options.contains_key("rationale") {
            return Err("--assessor and --rationale belong to assessed values only".to_owned());
        }
        if basis == "inherited" {
            self.fetch_quality(ASSIGNMENT_TYPE, reference)?;
        }

        let assignment = self.fetch_quality(ASSIGNMENT_TYPE, assignment_id)?;
        if let Some(ended) = assignment.text("ended_at") {
            return Err(format!(
                "{assignment_id} ended at {ended}; assign the characteristic again to record new values"
            ));
        }
        let characteristic_id = assignment.text("characteristic").unwrap_or_default();
        let characteristic = self.fetch_quality(CHARACTERISTIC_TYPE, &characteristic_id)?;
        match characteristic.text("value_space").as_deref() {
            Some("quantitative")
                if basis != "assessed" && value.replace(',', ".").parse::<f64>().is_err() =>
            {
                return Err(format!(
                    "{} is quantitative; {value} is not a number",
                    characteristic.text("name").unwrap_or_default()
                ));
            }
            Some("boolean") if value != "true" && value != "false" => {
                return Err("a boolean characteristic takes true or false".to_owned());
            }
            _ => {}
        }

        if of.is_some() {
            let count = value.parse::<u32>().is_ok();
            if characteristic.text("value_space").as_deref() != Some("quantitative")
                || basis == "assessed"
                || !count
            {
                return Err(
                    "--of belongs to a count: a whole value of 0 or more of a quantitative characteristic"
                        .to_owned(),
                );
            }
        }

        // A decimal comma is a decimal point in a measured quantity.
        let pointed;
        let value = if characteristic.text("value_space").as_deref() == Some("quantitative")
            && basis != "assessed"
        {
            pointed = value.replace(',', ".");
            pointed.as_str()
        } else {
            value
        };
        let requirement = assignment.text("requirement").unwrap_or_default();
        let judged = match crate::tolerance::within(value, &requirement) {
            _ if basis == "assessed" => String::new(),
            Some(true) => format!("; within {requirement}"),
            Some(false) => format!("; OUTSIDE the requirement {requirement}"),
            None => String::new(),
        };

        // What the record of the gauge said when the value was taken. A measurement with a
        // gauge that was out of service or past its calibration is recorded as it was, with
        // the caution said: a person decides what it is worth.
        let mut cautions = String::new();
        let gauge_state = gauge.as_ref().map(|(id, asset)| {
            let status = asset.text("status").unwrap_or_default();
            let due = asset
                .text("next_calibration_due")
                .map(|due| due.chars().take(10).collect::<String>());
            // ("registered" only says that no calibration was recorded here yet; the date it
            // was registered with is judged below.)
            if status == "out_of_service" {
                let _ = write!(cautions, "; CAUTION: gauge {id} is {status}");
            }
            match (&due, &date) {
                (Some(due), Some(date)) if due < date => {
                    let _ = write!(cautions, "; CAUTION: calibration of {id} was due {due}");
                }
                (None, _) => {
                    let _ = write!(cautions, "; CAUTION: {id} has no calibration on record");
                }
                _ => {}
            }
            format!(
                "{status}; calibration due {}",
                due.as_deref().unwrap_or("not set")
            )
        });

        let previous = assignment.text("value");
        let mut changes = ObjectChanges::default();
        for (name, new) in [
            (
                "value_gauge",
                gauge.as_ref().map(|(id, _)| reference_value(id)),
            ),
            ("value_gauge_state", gauge_state.map(|s| text_value(&s))),
            ("value_date", date.as_deref().map(text_value)),
            ("value_sample", sample.as_deref().map(text_value)),
            (
                "value_of",
                of.map(|of| PropertyValue::Number(f64::from(of))),
            ),
            ("value", Some(text_value(value))),
            ("value_basis", Some(PropertyValue::EnumValue(basis.clone()))),
            ("value_reference", Some(text_value(reference))),
            ("assessor", options.get("assessor").map(|v| text_value(v))),
            ("rationale", options.get("rationale").map(|v| text_value(v))),
        ] {
            changes.property_changes.insert(
                name.to_owned(),
                match new {
                    Some(new) => PropertyChange::Set(new),
                    None => PropertyChange::Remove,
                },
            );
        }
        self.update_quality_object(
            &ObjectId::new(assignment_id),
            changes,
            "quality.value.recorded",
            format!("value={}", previous.unwrap_or_else(|| "none".to_owned())),
            format!("value={value};basis={basis}"),
        )?;
        let subjective = if basis == "assessed" {
            " [subjective]"
        } else {
            ""
        };
        Ok(format!(
            "recorded value {value} on {assignment_id} ({basis}{subjective}){judged}{cautions}"
        ))
    }

    /// Marks one recorded value as wrong. Nothing is rewritten: the value stays in the
    /// history, a record says why it is wrong, and it is counted no more. When it was the
    /// current value of the assignment, the latest value that does count takes its place.
    pub(super) fn mark_value_wrong_inner(
        &mut self,
        assignment_id: &str,
        reading: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["reason"])?;
        let Some(reason) = options
            .get("reason")
            .filter(|reason| !reason.trim().is_empty())
        else {
            return Err("say why the value is wrong: --reason=<text>".to_owned());
        };
        self.fetch_quality(ASSIGNMENT_TYPE, assignment_id)?;
        let number = reading
            .parse::<u64>()
            .map_err(|_| format!("{reading} is not the number of a recorded value"))?;
        let values = recorded_values(&self.history, self.history.last_position())
            .into_iter()
            .filter(|value| value.assignment == assignment_id)
            .collect::<Vec<_>>();
        let Some(marked) = values.iter().find(|value| value.reading == number) else {
            return Err(format!(
                "{assignment_id} has {} recorded value(s); there is no value no. {number}",
                values.len()
            ));
        };
        if marked.wrong.is_some() {
            return Err(format!(
                "value no. {number} of {assignment_id} is already marked wrong"
            ));
        }
        let was_current = values
            .iter()
            .rfind(|value| value.wrong.is_none())
            .is_some_and(|latest| latest.reading == number);
        let now = values
            .iter()
            .rfind(|value| value.wrong.is_none() && value.reading != number);
        let wrong_value = marked.value.clone();

        self.create_quality_object(
            WRONG_VALUE_TYPE,
            BTreeMap::from([
                (
                    "assignment".to_owned(),
                    PropertyValue::Reference(ObjectId::new(assignment_id)),
                ),
                ("reading".to_owned(), PropertyValue::Number(number as f64)),
                ("value".to_owned(), text_value(&wrong_value)),
                ("reason".to_owned(), text_value(reason)),
            ]),
            BTreeSet::new(),
            format!("value no. {number} of {assignment_id} ({wrong_value}) is wrong: {reason}"),
        )?;

        let mut after = String::new();
        if was_current {
            // What the assignment holds is what it held when the latest good value was recorded.
            let earlier = now.and_then(|value| {
                self.history
                    .object_at(&ObjectId::new(assignment_id), value.position)
                    .map(|record| record.properties.clone())
            });
            let mut changes = ObjectChanges::default();
            for name in [
                "value",
                "value_basis",
                "value_reference",
                "assessor",
                "rationale",
                "value_gauge",
                "value_gauge_state",
                "value_date",
                "value_sample",
                "value_of",
            ] {
                changes.property_changes.insert(
                    name.to_owned(),
                    match earlier.as_ref().and_then(|earlier| earlier.get(name)) {
                        Some(value) => PropertyChange::Set(value.clone()),
                        None => PropertyChange::Remove,
                    },
                );
            }
            let current = now.map_or("none", |value| value.value.as_str()).to_owned();
            self.update_quality_object(
                &ObjectId::new(assignment_id),
                changes,
                "quality.value.marked-wrong",
                format!("value={wrong_value}"),
                format!("value={current}"),
            )?;
            after = format!("; the current value is now {current}");
        }
        Ok(format!(
            "marked value no. {number} ({wrong_value}) of {assignment_id} as wrong{after}"
        ))
    }

    /// Ends the validity of an assignment. Nothing is deleted: the assignment, its values
    /// and its history stay, and a new assignment of the same characteristic may follow
    /// (SPEC-008 Section 5, rule 4).
    pub(super) fn end_assignment_inner(
        &mut self,
        assignment_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["reason"])?;
        let reason = options
            .get("reason")
            .ok_or_else(|| "--reason is required to end an assignment".to_owned())?;
        let assignment = self.fetch_quality(ASSIGNMENT_TYPE, assignment_id)?;
        if let Some(ended) = assignment.text("ended_at") {
            return Err(format!("{assignment_id} already ended at {ended}"));
        }
        let ended_at = self.clock.next_timestamp();
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "ended_at".to_owned(),
            PropertyChange::Set(PropertyValue::DateTime(ended_at.clone())),
        );
        changes.property_changes.insert(
            "ended_reason".to_owned(),
            PropertyChange::Set(text_value(reason)),
        );
        self.update_quality_object(
            &ObjectId::new(assignment_id),
            changes,
            "quality.assignment.ended",
            "active".to_owned(),
            format!("ended: {reason}"),
        )?;
        Ok(format!("ended {assignment_id} at {ended_at}: {reason}"))
    }

    /// Records that one assignment (the cause) affects another (the effect).
    ///
    /// Every dependency points from cause to effect; the kind names how.
    pub(super) fn add_dependency_inner(
        &mut self,
        cause_id: &str,
        effect_id: &str,
        kind: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["evidence", "direction", "note"])?;
        if !DEPENDENCY_KINDS.contains(&kind) {
            return Err(format!(
                "dependency kind {kind} is not allowed; allowed: {}",
                DEPENDENCY_KINDS.join(", ")
            ));
        }
        let evidence = choose(
            &options,
            "evidence",
            &EVIDENCE_STATUSES,
            Some("hypothesized"),
        )?
        .unwrap_or_else(|| "hypothesized".to_owned());
        let direction = choose(
            &options,
            "direction",
            &EFFECT_DIRECTIONS,
            Some("unspecified"),
        )?
        .unwrap_or_else(|| "unspecified".to_owned());
        if cause_id == effect_id {
            return Err("a characteristic cannot depend on itself".to_owned());
        }
        for id in [cause_id, effect_id] {
            let assignment = self.fetch_quality(ASSIGNMENT_TYPE, id)?;
            if let Some(ended) = assignment.text("ended_at") {
                return Err(format!(
                    "{id} ended at {ended}; a dependency needs active assignments"
                ));
            }
        }
        let existing = rows(&self.query_quality(
            DEPENDENCY_TYPE,
            None,
            Some(Predicate::And(vec![
                equals("from", reference_value(cause_id)),
                equals("to", reference_value(effect_id)),
                equals("kind", PropertyValue::EnumValue(kind.to_owned())),
            ])),
        )?);
        if let Some(duplicate) = existing.first() {
            return Err(format!(
                "{cause_id} already {kind} {effect_id} ({})",
                duplicate.id
            ));
        }

        let mut properties = BTreeMap::from([
            ("from".to_owned(), reference_value(cause_id)),
            ("to".to_owned(), reference_value(effect_id)),
            ("kind".to_owned(), PropertyValue::EnumValue(kind.to_owned())),
            (
                "evidence_status".to_owned(),
                PropertyValue::EnumValue(evidence.clone()),
            ),
            (
                "effect_direction".to_owned(),
                PropertyValue::EnumValue(direction.clone()),
            ),
        ]);
        if let Some(note) = options.get("note") {
            properties.insert("note".to_owned(), text_value(note));
        }
        let id = self.create_quality_object(
            DEPENDENCY_TYPE,
            properties,
            BTreeSet::new(),
            format!("{cause_id} {kind} {effect_id} ({evidence})"),
        )?;
        Ok(format!(
            "created {DEPENDENCY_TYPE} {id}: {cause_id} --{kind}/{evidence}/{direction}--> {effect_id}"
        ))
    }

    /// Text outline of the System Characteristics Diagram: subjects by structure,
    /// their characteristics and values, the dependencies, and derived findings.
    pub fn show_characteristics(&mut self, subject_id: Option<&str>) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let view = self.load_quality_view()?;
        let roots = match subject_id {
            Some(id) => {
                self.fetch_quality(SUBJECT_TYPE, id)?;
                vec![id.to_owned()]
            }
            None => self.root_subjects()?,
        };

        let mut output = String::from("System Characteristics Diagram\n");
        if view.subjects.is_empty() {
            output.push_str("  no subjects yet; add one with add-subject\n");
        }
        for root in &roots {
            let children = self.subject_children(root)?;
            view.render_subject(root, 0, &children, &mut output);
        }

        output.push_str("Dependencies (cause -> effect):\n");
        if view.dependencies.is_empty() {
            output.push_str("  none\n");
        }
        for dependency in &view.dependencies {
            let _ = writeln!(
                output,
                "  {} {} --{}/{}/{}--> {} {}",
                dependency.text("from").unwrap_or_default(),
                view.assignment_label(&dependency.text("from").unwrap_or_default()),
                dependency.text("kind").unwrap_or_default(),
                dependency.text("evidence_status").unwrap_or_default(),
                dependency.text("effect_direction").unwrap_or_default(),
                dependency.text("to").unwrap_or_default(),
                view.assignment_label(&dependency.text("to").unwrap_or_default()),
            );
        }

        output.push_str("Findings:\n");
        let findings = self.findings(&view)?;
        if findings.is_empty() {
            output.push_str("  none\n");
        }
        for finding in findings {
            let _ = writeln!(output, "  - {finding}");
        }
        Ok(output)
    }

    /// What drives (`upstream`) or is driven by (`downstream`) one assignment.
    pub fn show_impact(
        &mut self,
        assignment_id: &str,
        direction: &str,
        depth: Option<&str>,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let traversal_direction = match direction {
            "upstream" => TraversalDirection::Inbound,
            "downstream" => TraversalDirection::Outbound,
            other => {
                return Err(format!(
                    "direction must be upstream or downstream, got {other}"
                ))
            }
        };
        let depth = match depth {
            None => DEFAULT_IMPACT_DEPTH,
            Some(depth) => depth
                .parse::<usize>()
                .ok()
                .filter(|depth| *depth > 0)
                .ok_or_else(|| format!("depth must be a positive whole number, got {depth}"))?,
        };
        self.fetch_quality(ASSIGNMENT_TYPE, assignment_id)?;
        let view = self.load_quality_view()?;
        let reached = rows(&self.query_graph(
            TraversalSpec::new(traversal_direction, depth, BTreeSet::new()),
            by_id(assignment_id),
        )?);

        let mut output = format!(
            "Impact {direction} of {assignment_id} {} (depth {depth})\n",
            view.assignment_label(assignment_id)
        );
        let others = reached
            .iter()
            .filter(|row| row.traversal.as_ref().is_some_and(|t| t.depth > 0))
            .collect::<Vec<_>>();
        if others.is_empty() {
            output.push_str("  nothing reached\n");
        }
        for row in others {
            let Some(position) = &row.traversal else {
                continue;
            };
            let edge = position
                .reached_by
                .as_ref()
                .map(|hop| match hop.direction {
                    TraversalDirection::Outbound => {
                        format!(
                            "{} --{}--> {}",
                            hop.from_record_id, hop.relation_type, row.id
                        )
                    }
                    _ => format!(
                        "{} --{}--> {}",
                        row.id, hop.relation_type, hop.from_record_id
                    ),
                })
                .unwrap_or_default();
            let _ = writeln!(
                output,
                "  depth {}  {} {}  ({edge})",
                position.depth,
                row.id,
                view.assignment_label(&row.id),
            );
        }
        Ok(output)
    }

    fn subject_children(&self, root: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
        let descendants = rows(&self.query_quality(
            SUBJECT_TYPE,
            Some(TraversalSpec::new(
                TraversalDirection::Inbound,
                MAX_TRAVERSAL_DEPTH,
                BTreeSet::from([PART_OF.to_owned()]),
            )),
            Some(by_id(root)),
        )?);
        let mut children = BTreeMap::<String, Vec<String>>::new();
        for row in &descendants {
            if let Some(hop) = row.traversal.as_ref().and_then(|t| t.reached_by.as_ref()) {
                children
                    .entry(hop.from_record_id.clone())
                    .or_default()
                    .push(row.id.clone());
            }
        }
        for ids in children.values_mut() {
            ids.sort();
        }
        Ok(children)
    }

    /// The System Characteristics Diagram as Graphviz DOT text: subjects are nested
    /// clusters following the structure, assignments are nodes, dependencies are edges
    /// drawn by evidence status. The output depends only on the stored data, so equal
    /// data gives byte-identical text.
    pub fn export_characteristics(&mut self) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let view = self.load_quality_view()?;
        let mut output = String::from(
            "digraph characteristics {\n  rankdir=LR;\n  node [shape=box, fontname=\"Helvetica\"];\n  edge [fontname=\"Helvetica\", fontsize=10];\n",
        );
        for root in self.root_subjects()? {
            let children = self.subject_children(&root)?;
            view.dot_cluster(&root, 1, &children, &mut output);
        }
        for dependency in &view.dependencies {
            let kind = dependency.text("kind").unwrap_or_default();
            let evidence = dependency.text("evidence_status").unwrap_or_default();
            let direction = dependency.text("effect_direction").unwrap_or_default();
            let mut label = format!("{kind}\n{evidence}");
            let mut attributes = match evidence.as_str() {
                "known" | "experimentally_validated" => "style=solid".to_owned(),
                "statistically_observed" => "style=dashed".to_owned(),
                _ => "style=dotted".to_owned(),
            };
            if direction != "unspecified" {
                label.push_str(&format!("\n{direction}"));
            }
            if direction == "negative" {
                attributes.push_str(", arrowhead=tee");
            }
            let _ = writeln!(
                output,
                "  \"{}\" -> \"{}\" [label=\"{}\", {attributes}];",
                dot_escape(&dependency.text("from").unwrap_or_default()),
                dot_escape(&dependency.text("to").unwrap_or_default()),
                dot_escape(&label),
            );
        }
        output.push_str("}\n");
        Ok(output)
    }

    fn root_subjects(&mut self) -> Result<Vec<String>, String> {
        let mut roots = Vec::new();
        for subject in rows(&self.query_quality(SUBJECT_TYPE, None, None)?) {
            // Starting records are depth 0; a parent would add a second item.
            let reached = rows(&self.query_quality(
                SUBJECT_TYPE,
                Some(TraversalSpec::new(
                    TraversalDirection::Outbound,
                    1,
                    BTreeSet::from([PART_OF.to_owned()]),
                )),
                Some(by_id(&subject.id)),
            )?);
            if reached.len() == 1 {
                roots.push(subject.id);
            }
        }
        Ok(roots)
    }

    fn findings(&self, view: &QualityView) -> Result<Vec<String>, String> {
        let mut findings = Vec::new();
        for assignment in &view.assignments {
            if assignment.text("ended_at").is_some() {
                continue;
            }
            let label = view.assignment_label(&assignment.id);
            let role = assignment.text("role").unwrap_or_default();
            if role != "required" && assignment.text("value").is_none() {
                findings.push(format!("{} {label} has no value recorded", assignment.id));
            }
            let characteristic_id = assignment.text("characteristic").unwrap_or_default();
            let significance = view
                .characteristics
                .get(&characteristic_id)
                .and_then(|row| row.text("significance"))
                .unwrap_or_default();
            if matches!(significance.as_str(), "safety" | "critical")
                && assignment.text("value_basis").as_deref() == Some("assessed")
            {
                findings.push(format!(
                    "{} {label} is {significance} but its only evidence is a subjective assessment",
                    assignment.id
                ));
            }
        }
        for (id, row) in &view.characteristics {
            if !view
                .assignments
                .iter()
                .any(|assignment| assignment.text("characteristic").as_deref() == Some(id))
            {
                findings.push(format!(
                    "{id} {} is not assigned to any subject",
                    row.text("name").unwrap_or_default()
                ));
            }
        }
        for dependency in &view.dependencies {
            let cause = dependency.text("from").unwrap_or_default();
            let effect = dependency.text("to").unwrap_or_default();
            let downstream = rows(&self.query_graph(
                TraversalSpec::new(
                    TraversalDirection::Outbound,
                    MAX_TRAVERSAL_DEPTH,
                    BTreeSet::new(),
                ),
                by_id(&effect),
            )?);
            if downstream.iter().any(|row| row.id == cause) {
                findings.push(format!(
                    "dependency {} ({cause} -> {effect}) is part of a cycle",
                    dependency.id
                ));
            }
        }
        Ok(findings)
    }

    fn load_quality_view(&self) -> Result<QualityView, String> {
        let by_id = |rows: Vec<Row>| {
            rows.into_iter()
                .map(|row| (row.id.clone(), row))
                .collect::<BTreeMap<_, _>>()
        };
        Ok(QualityView {
            levels: by_id(rows(&self.query_quality(LEVEL_TYPE, None, None)?)),
            subjects: by_id(rows(&self.query_quality(SUBJECT_TYPE, None, None)?)),
            characteristics: by_id(rows(&self.query_quality(
                CHARACTERISTIC_TYPE,
                None,
                None,
            )?)),
            assignments: rows(&self.query_quality(ASSIGNMENT_TYPE, None, None)?),
            dependencies: rows(&self.query_quality(DEPENDENCY_TYPE, None, None)?),
        })
    }

    /// Quality objects are only ever added, so their count identifies the policy.
    fn with_quality_policy<T>(
        &self,
        run: impl FnOnce(&open_eqms_security::SecurityEngine) -> T,
    ) -> Result<T, String> {
        let mut cache = self.quality_policy_cache.borrow_mut();
        let current = self.quality_objects.len();
        if !matches!(&*cache, Some((count, _)) if *count == current) {
            let engine = demo_query_security_engine_for_records(
                QUALITY_SOURCE,
                self.quality_objects
                    .iter()
                    .map(|(id, object)| (object.type_name.clone(), id.as_str().to_owned())),
            )?;
            *cache = Some((current, engine));
        }
        let (_, engine) = cache.as_ref().expect("policy cached above");
        Ok(run(engine))
    }

    fn run_quality_query(
        &self,
        provider: &ObjectRuntimeQuerySource,
        traversal: Option<TraversalSpec>,
        predicate: Option<Predicate>,
    ) -> Result<QueryResult, String> {
        self.with_quality_policy(|policy| {
            self.execute_quality(provider, policy, traversal, predicate)
        })?
    }

    fn execute_quality(
        &self,
        provider: &ObjectRuntimeQuerySource,
        policy: &open_eqms_security::SecurityEngine,
        traversal: Option<TraversalSpec>,
        predicate: Option<Predicate>,
    ) -> Result<QueryResult, String> {
        let source = QuerySourceRef::new(QUALITY_SOURCE);
        let presentation = if traversal.is_some() {
            PresentationType::LinkedObjectView
        } else {
            PresentationType::RecordSet
        };
        let mut query = QueryDefinition::new(
            source,
            self.temporal_scope(),
            traversal,
            PartialResultPolicy::AllowIncomplete,
            presentation,
        );
        if let Some(predicate) = predicate {
            query = query.with_predicate(predicate);
        }
        QueryEngine::new()
            .execute_one_shot(
                provider,
                policy,
                QueryExecutionRequest {
                    query,
                    caller_context: QueryCallerPermissionContext::new(DEMO_CALLER_CONTEXT),
                    result_id: QueryResultId::new("demo-query-quality"),
                    pagination: Pagination::unpaginated(),
                },
            )
            .map_err(|error| error.to_string())
    }

    /// The records of one quality type that `keep` accepts, as the current view sees them,
    /// read through the Query Engine. Only they are copied and given a rule, so asking for
    /// one identity or one name costs about the same however many records there are.
    fn query_only(
        &self,
        type_name: &str,
        predicate: Option<Predicate>,
        keep: impl Fn(&ObjectRecord) -> bool,
    ) -> Result<QueryResult, String> {
        let object_type = quality_type_ref(type_name);
        let wanted = |record: &ObjectRecord| record.object_type == object_type && keep(record);
        let mut records = Vec::new();
        match self.view_position {
            Some(position) => records.extend(
                self.history
                    .state_at(position)
                    .into_iter()
                    .filter(|record| wanted(record)),
            ),
            None => self
                .quality_runtime
                .visit_all_objects(|record| {
                    if wanted(record) {
                        records.push(record.clone());
                    }
                    Ok(())
                })
                .map_err(|error| error.to_string())?,
        }
        self.query_these(object_type, records, predicate)
    }

    /// Runs the query of one type over records already picked out: each is authorized and
    /// the predicate applies, as for any query.
    fn query_these(
        &self,
        object_type: ObjectTypeRef,
        records: Vec<ObjectRecord>,
        predicate: Option<Predicate>,
    ) -> Result<QueryResult, String> {
        let policy = demo_query_security_engine_for_records(
            QUALITY_SOURCE,
            records.iter().filter_map(|record| {
                let object = self.quality_objects.get(&record.id)?;
                Some((object.type_name.clone(), record.id.as_str().to_owned()))
            }),
        )?;
        let provider = ObjectRuntimeQuerySource::new(
            QuerySourceRef::new(QUALITY_SOURCE),
            object_type.clone(),
            self.quality_runtime.clone(),
        )
        .over(records);
        self.execute_quality(&provider, &policy, None, predicate)
    }

    fn query_quality(
        &self,
        type_name: &str,
        traversal: Option<TraversalSpec>,
        predicate: Option<Predicate>,
    ) -> Result<QueryResult, String> {
        // Only the plain "all of this type" is kept while a page asks for that again.
        let plain = traversal.is_none() && predicate.is_none();
        if plain {
            if let Some(known) = self
                .reads
                .borrow()
                .as_ref()
                .and_then(|reads| reads.get(type_name))
            {
                return Ok(known.clone());
            }
        }
        let provider = ObjectRuntimeQuerySource::new(
            QuerySourceRef::new(QUALITY_SOURCE),
            quality_type_ref(type_name),
            self.quality_runtime.clone(),
        );
        let provider = self.in_view(provider);
        let result = self.run_quality_query(&provider, traversal, predicate)?;
        if plain {
            if let Some(reads) = self.reads.borrow_mut().as_mut() {
                reads.insert(type_name.to_owned(), result.clone());
            }
        }
        Ok(result)
    }

    /// The records of a type whose text field is `value`, upper and lower case taken as one:
    /// what a check for a name that is taken asks.
    fn named(&self, type_name: &str, property: &str, value: &str) -> Result<Vec<Row>, String> {
        let same = |record: &ObjectRecord| {
            matches!(
                record.properties.get(property),
                Some(PropertyValue::Text { value: known, .. }) if known.eq_ignore_ascii_case(value)
            )
        };
        // As things are now, the store knows who has the name; a look into the past reads
        // the history.
        let result = match self.view_position {
            None => {
                let object_type = quality_type_ref(type_name);
                let records =
                    self.object_transaction_store
                        .with_text(&object_type, property, value);
                self.query_these(object_type, records, None)?
            }
            Some(_) => self.query_only(type_name, None, same)?,
        };
        let mut found = rows(&result);
        found.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        Ok(found)
    }

    /// The records of a type that have all these values. The same rows a query over the whole
    /// type gives with these conditions, at the cost of the ones that match.
    fn query_equal(
        &self,
        type_name: &str,
        values: &[(&str, PropertyValue)],
    ) -> Result<Vec<Row>, String> {
        // Narrows no further than the conditions below, which still decide: a text is
        // compared without its language here.
        let near = |record: &ObjectRecord| {
            values.iter().all(
                |(field, wanted)| match (record.properties.get(*field), wanted) {
                    (
                        Some(PropertyValue::Text { value: held, .. }),
                        PropertyValue::Text { value, .. },
                    ) => held == value,
                    (held, wanted) => held == Some(wanted),
                },
            )
        };
        let conditions = values
            .iter()
            .map(|(field, value)| equals(field, value.clone()))
            .collect();
        Ok(rows(&self.query_only(
            type_name,
            Some(Predicate::And(conditions)),
            near,
        )?))
    }

    /// Assignments connected by the dependency Objects the demo knows about.
    fn query_graph(
        &self,
        traversal: TraversalSpec,
        predicate: Predicate,
    ) -> Result<QueryResult, String> {
        let provider = ObjectRuntimeQuerySource::new(
            QuerySourceRef::new(QUALITY_SOURCE),
            quality_type_ref(ASSIGNMENT_TYPE),
            self.quality_runtime.clone(),
        )
        .with_reified_edges(ReifiedEdges {
            object_type: quality_type_ref(DEPENDENCY_TYPE),
            readable: self
                .quality_objects
                .iter()
                .filter(|(_, object)| object.type_name == DEPENDENCY_TYPE)
                .map(|(id, _)| id.clone())
                .collect(),
            from_property: "from".to_owned(),
            to_property: "to".to_owned(),
            kind_property: "kind".to_owned(),
        });
        let provider = self.in_view(provider);
        self.run_quality_query(&provider, Some(traversal), Some(predicate))
    }

    /// One text field of a quality Object as the current view sees it, read through the
    /// Query Engine; `None` when the Object or the field is not there.
    pub(super) fn quality_text(&self, type_name: &str, id: &str, field: &str) -> Option<String> {
        self.fetch_quality(type_name, id).ok()?.text(field)
    }

    fn fetch_quality(&self, type_name: &str, id: &str) -> Result<Row, String> {
        let one = |record: &ObjectRecord| record.id.as_str() == id;
        rows(&self.query_only(type_name, Some(by_id(id)), one)?)
            .into_iter()
            .next()
            .ok_or_else(|| format!("{id} is not a {type_name}"))
    }

    fn create_quality_object(
        &mut self,
        type_name: &str,
        properties: BTreeMap<String, PropertyValue>,
        relations: BTreeSet<Relation>,
        summary: String,
    ) -> Result<ObjectId, String> {
        self.ensure_metadata_registered()?;
        let created = self
            .quality_runtime
            .create_object(CreateObjectRequest {
                object_type: quality_type_ref(type_name),
                properties,
                relations,
                lifecycle_state: LifecycleState::new("active"),
                ownership: OwnershipInfo::new(ObjectId::new("demo-operator"), BTreeSet::new()),
                permission_scope: PermissionScopeRef::new("demo-local-scope"),
                retention_rule: None,
                external_references: BTreeSet::new(),
                comments_ref: None,
                attachments_ref: None,
            })
            .map_err(|error| error.to_string())?;
        let id = created.object_id;

        let operation = format!("{type_name}.created");
        let transaction = self
            .transaction_engine
            .append_transaction(AppendTransactionRequest {
                schema_version: TransactionSchemaVersion::new(1),
                level: TransactionLevel::Level1,
                object_id: id.clone(),
                operation: OperationDescriptor::new(operation.clone()),
                old_value: text_value("no_prior_object"),
                new_value: text_value(&summary),
                actor: ActorRef::new("demo-operator"),
                device: DeviceRef::new("demo-cli"),
                site: Some(SiteRef::new("demo-site")),
                edit_timestamp: TransactionTimestamp::new(self.clock.next_timestamp()),
                base_version: Version::new(0),
                resulting_version: Version::initial(),
                server_receipt_time: None,
                prior_reference: None,
                prior_transaction_hash: None,
                rule_evaluation: None,
                signer: None,
                signer_role: None,
                signature_meaning: None,
                authentication_evidence: None,
                signed_revision: None,
                reason: None,
                signing_timestamp: None,
                signature: None,
            })
            .map_err(|error| {
                format!("{id} was created but its audit transaction failed: {error}")
            })?;
        let AppendTransactionResult::Committed(committed) = transaction else {
            return Err(format!(
                "{id} was created but its transaction was not committed"
            ));
        };
        self.track_transaction(committed.transaction_id.to_string());
        self.quality_objects.insert(
            id.clone(),
            QualityObject {
                type_name: type_name.to_owned(),
                creation_transaction: committed.transaction_id,
            },
        );
        self.append_quality_event(&operation, &id, &summary)?;
        Ok(id)
    }

    fn update_quality_object(
        &mut self,
        object_id: &ObjectId,
        changes: ObjectChanges,
        operation: &str,
        old_value: String,
        new_value: String,
    ) -> Result<(), String> {
        let creation_transaction = self
            .quality_objects
            .get(object_id)
            .map(|object| object.creation_transaction.clone())
            .ok_or_else(|| format!("{object_id} was not created by this application"))?;
        let current = self
            .quality_runtime
            .read_object(object_id)
            .map_err(|error| error.to_string())?;
        let unit_of_work = UnitOfWork::new(format!(
            "uow-quality-{}-{}",
            object_id.as_str(),
            self.appended_transactions.len()
        ));
        self.object_transaction_store
            .begin_shared_unit_of_work(&unit_of_work)?;

        let updated = match self.quality_runtime.update_object_in_unit_of_work(
            UpdateObjectRequest {
                object_id: object_id.clone(),
                base_version: current.version,
                changes,
            },
            &unit_of_work,
        ) {
            Ok(updated) => updated,
            Err(error) => {
                let _ = self
                    .object_transaction_store
                    .rollback_shared_unit_of_work(&unit_of_work);
                return Err(error.to_string());
            }
        };

        let staged = self.transaction_engine.append_transaction_in_unit_of_work(
            AppendTransactionRequest {
                schema_version: TransactionSchemaVersion::new(1),
                level: TransactionLevel::Level2,
                object_id: object_id.clone(),
                operation: OperationDescriptor::new(operation),
                old_value: text_value(&old_value),
                new_value: text_value(&new_value),
                actor: ActorRef::new("demo-operator"),
                device: DeviceRef::new("demo-cli"),
                site: Some(SiteRef::new("demo-site")),
                edit_timestamp: TransactionTimestamp::new(self.clock.next_timestamp()),
                base_version: current.version,
                resulting_version: updated.version,
                server_receipt_time: Some(TransactionTimestamp::new(self.clock.next_timestamp())),
                prior_reference: Some(PriorReference::Transaction(creation_transaction)),
                prior_transaction_hash: None,
                rule_evaluation: None,
                signer: None,
                signer_role: None,
                signature_meaning: None,
                authentication_evidence: None,
                signed_revision: None,
                reason: None,
                signing_timestamp: None,
                signature: None,
            },
            &unit_of_work,
        );
        let transaction_id = match staged {
            Ok(AppendTransactionResult::Staged(staged)) => staged.transaction_id,
            Ok(AppendTransactionResult::Committed(_)) | Err(_) => {
                let _ = self
                    .object_transaction_store
                    .rollback_shared_unit_of_work(&unit_of_work);
                return Err(format!(
                    "{object_id} was not changed: the audit transaction could not be staged"
                ));
            }
        };
        if let Err(error) = self
            .object_transaction_store
            .commit_shared_unit_of_work(&unit_of_work, &mut DemoCryptographicProvider::default())
        {
            let _ = self
                .object_transaction_store
                .rollback_shared_unit_of_work(&unit_of_work);
            return Err(format!("{object_id} was not changed: {error}"));
        }
        self.track_transaction(transaction_id.to_string());
        self.append_quality_event(operation, object_id, &new_value)
    }

    fn append_quality_event(
        &mut self,
        operation: &str,
        object_id: &ObjectId,
        summary: &str,
    ) -> Result<(), String> {
        let timestamp = self.clock.next_event_timestamp();
        let result = self
            .event_engine
            .append_event(AppendEventRequest {
                event_type: recorded_event_type_ref(),
                payload: BTreeMap::from([
                    ("operation".to_owned(), text_value(operation)),
                    (
                        "object_id".to_owned(),
                        PropertyValue::Reference(object_id.clone()),
                    ),
                    ("summary".to_owned(), text_value(summary)),
                ]),
                occurred_at: timestamp.clone(),
                recorded_at: timestamp,
                source: EventSource::new("demo-cli"),
                object_refs: BTreeSet::from([object_id.clone()]),
                correlation_id: None,
                causation_id: None,
            })
            .map_err(|error| {
                format!("{object_id} changed but its event was not appended: {error}")
            })?;
        self.track_appended_event(&result);
        Ok(())
    }
}

impl DemoApp {
    /// Counts of how well the recorded characteristics are evidenced right now (or in the
    /// past state the app is looking at). Counts only; the labels are fixed so two points
    /// in time can be compared line by line.
    pub(super) fn evaluation_counters(&mut self) -> Result<Vec<(String, i64)>, String> {
        self.ensure_metadata_registered()?;
        let view = self.load_quality_view()?;
        let active = view
            .assignments
            .iter()
            .filter(|assignment| assignment.text("ended_at").is_none())
            .collect::<Vec<_>>();
        let with_basis = |basis: &str| {
            active
                .iter()
                .filter(|assignment| assignment.text("value_basis").as_deref() == Some(basis))
                .count() as i64
        };
        let significant = active
            .iter()
            .filter(|assignment| {
                let significance = view
                    .characteristics
                    .get(&assignment.text("characteristic").unwrap_or_default())
                    .and_then(|row| row.text("significance"));
                matches!(significance.as_deref(), Some("safety") | Some("critical"))
            })
            .collect::<Vec<_>>();
        let by_evidence = |status: &str| {
            view.dependencies
                .iter()
                .filter(|dependency| dependency.text("evidence_status").as_deref() == Some(status))
                .count() as i64
        };

        let mut counters = vec![
            ("structure levels".to_owned(), view.levels.len() as i64),
            ("subjects".to_owned(), view.subjects.len() as i64),
            (
                "characteristics defined".to_owned(),
                view.characteristics.len() as i64,
            ),
            ("assignments active".to_owned(), active.len() as i64),
            (
                "assignments ended".to_owned(),
                (view.assignments.len() - active.len()) as i64,
            ),
        ];
        for basis in [
            "measured",
            "calculated",
            "declared",
            "simulated",
            "inherited",
        ] {
            counters.push((format!("active, {basis} value"), with_basis(basis)));
        }
        counters.extend([
            (
                "active, subjective (assessed) value".to_owned(),
                with_basis("assessed"),
            ),
            (
                "active, no value recorded".to_owned(),
                active
                    .iter()
                    .filter(|assignment| assignment.text("value").is_none())
                    .count() as i64,
            ),
            (
                "safety or critical, active".to_owned(),
                significant.len() as i64,
            ),
            (
                "safety or critical, subjective value only".to_owned(),
                significant
                    .iter()
                    .filter(|assignment| {
                        assignment.text("value_basis").as_deref() == Some("assessed")
                    })
                    .count() as i64,
            ),
            (
                "safety or critical, no value recorded".to_owned(),
                significant
                    .iter()
                    .filter(|assignment| assignment.text("value").is_none())
                    .count() as i64,
            ),
            ("dependencies".to_owned(), view.dependencies.len() as i64),
        ]);
        for status in EVIDENCE_STATUSES {
            counters.push((format!("dependencies, {status}"), by_evidence(status)));
        }
        Ok(counters)
    }
}

struct QualityView {
    levels: BTreeMap<String, Row>,
    subjects: BTreeMap<String, Row>,
    characteristics: BTreeMap<String, Row>,
    assignments: Vec<Row>,
    dependencies: Vec<Row>,
}

impl QualityView {
    fn assignment(&self, id: &str) -> Option<&Row> {
        self.assignments.iter().find(|row| row.id == id)
    }

    fn assignment_label(&self, id: &str) -> String {
        let Some(assignment) = self.assignment(id) else {
            return "(unknown assignment)".to_owned();
        };
        let characteristic = self
            .characteristics
            .get(&assignment.text("characteristic").unwrap_or_default())
            .and_then(|row| row.text("name"))
            .unwrap_or_default();
        let subject = self
            .subjects
            .get(&assignment.text("subject").unwrap_or_default())
            .and_then(|row| row.text("name"))
            .unwrap_or_default();
        let ended = if assignment.text("ended_at").is_some() {
            " (ended)"
        } else {
            ""
        };
        format!("[{characteristic} @ {subject}]{ended}")
    }

    fn dot_cluster(
        &self,
        id: &str,
        depth: usize,
        children: &BTreeMap<String, Vec<String>>,
        output: &mut String,
    ) {
        let Some(subject) = self.subjects.get(id) else {
            return;
        };
        let pad = "  ".repeat(depth);
        let level = self
            .levels
            .get(&subject.text("level").unwrap_or_default())
            .and_then(|row| row.text("name"))
            .unwrap_or_default();
        let _ = writeln!(output, "{pad}subgraph \"cluster_{}\" {{", dot_id(id));
        let _ = writeln!(
            output,
            "{pad}  label=\"{}\";",
            dot_escape(&format!(
                "{} ({level})",
                subject.text("name").unwrap_or_default()
            ))
        );
        for assignment in self
            .assignments
            .iter()
            .filter(|row| row.text("subject").as_deref() == Some(id))
        {
            let characteristic = self
                .characteristics
                .get(&assignment.text("characteristic").unwrap_or_default());
            let name = characteristic
                .and_then(|row| row.text("name"))
                .unwrap_or_default();
            let unit = characteristic
                .and_then(|row| row.text("unit"))
                .map(|unit| format!(" {unit}"))
                .unwrap_or_default();
            let mut label = format!("{name}\n{}", assignment.text("role").unwrap_or_default());
            let mut attributes = String::new();
            match assignment.text("value") {
                None => label.push_str("\nno value"),
                Some(value) => {
                    let basis = assignment.text("value_basis").unwrap_or_default();
                    if basis == "assessed" {
                        label.push_str(&format!("\n{value} (subjective)"));
                        attributes.push_str(", style=dashed");
                    } else {
                        label.push_str(&format!("\n{value}{unit} ({basis})"));
                    }
                }
            }
            if assignment.text("ended_at").is_some() {
                label.push_str("\nENDED");
                attributes.push_str(", color=gray, fontcolor=gray");
            }
            let significance = characteristic
                .and_then(|row| row.text("significance"))
                .unwrap_or_default();
            if matches!(significance.as_str(), "safety" | "critical") {
                attributes.push_str(", penwidth=2");
            }
            let _ = writeln!(
                output,
                "{pad}  \"{}\" [label=\"{}\"{attributes}];",
                dot_escape(&assignment.id),
                dot_escape(&label)
            );
        }
        for child in children.get(id).into_iter().flatten() {
            self.dot_cluster(child, depth + 1, children, output);
        }
        let _ = writeln!(output, "{pad}}}");
    }

    fn render_subject(
        &self,
        id: &str,
        indent: usize,
        children: &BTreeMap<String, Vec<String>>,
        output: &mut String,
    ) {
        let pad = "  ".repeat(indent + 1);
        let Some(subject) = self.subjects.get(id) else {
            return;
        };
        let level = self
            .levels
            .get(&subject.text("level").unwrap_or_default())
            .and_then(|row| row.text("name"))
            .unwrap_or_default();
        let _ = writeln!(
            output,
            "{pad}{id} {} (level: {level})",
            subject.text("name").unwrap_or_default()
        );
        for assignment in self
            .assignments
            .iter()
            .filter(|row| row.text("subject").as_deref() == Some(id))
        {
            let characteristic = self
                .characteristics
                .get(&assignment.text("characteristic").unwrap_or_default());
            let name = characteristic
                .and_then(|row| row.text("name"))
                .unwrap_or_default();
            let mut classification = Vec::new();
            for field in ["kind", "domain", "significance"] {
                if let Some(value) = characteristic.and_then(|row| row.text(field)) {
                    if value != "none" {
                        classification.push(value);
                    }
                }
            }
            let unit = characteristic
                .and_then(|row| row.text("unit"))
                .map(|unit| format!(" {unit}"))
                .unwrap_or_default();
            let _ = write!(
                output,
                "{pad}  {} {name} [{}] {}",
                assignment.id,
                classification.join(", "),
                assignment.text("role").unwrap_or_default(),
            );
            if let Some(requirement) = assignment.text("requirement") {
                let _ = write!(output, ", requirement: {requirement}");
            }
            match assignment.text("value") {
                None => output.push_str(", value: none"),
                Some(value) => {
                    let basis = assignment.text("value_basis").unwrap_or_default();
                    let reference = assignment.text("value_reference").unwrap_or_default();
                    if basis == "assessed" {
                        let _ = write!(
                            output,
                            ", value: {value} [SUBJECTIVE: scale {reference}, assessor {}, rationale: {}]",
                            assignment.text("assessor").unwrap_or_default(),
                            assignment.text("rationale").unwrap_or_default(),
                        );
                    } else {
                        let _ = write!(output, ", value: {value}{unit} ({basis}: {reference})");
                    }
                }
            }
            let pinned = assignment.number("definition_version").unwrap_or(1.0);
            let _ = write!(output, ", definition v{pinned}");
            if let Some(ended) = assignment.text("ended_at") {
                let _ = write!(
                    output,
                    ", ENDED {ended}: {}",
                    assignment.text("ended_reason").unwrap_or_default()
                );
            }
            output.push('\n');
        }
        for child in children.get(id).into_iter().flatten() {
            self.render_subject(child, indent + 1, children, output);
        }
    }
}

/// Escapes text for a double-quoted DOT string. Newlines become the DOT line break.
fn dot_escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => {}
            other => escaped.push(other),
        }
    }
    escaped
}

/// Reduces an identifier to characters DOT accepts in a cluster name.
fn dot_id(id: &str) -> String {
    id.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect()
}
