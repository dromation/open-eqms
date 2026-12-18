//! PPAP (demo content, `ppap_model`): a part, its submissions at a level, the 18 elements of a
//! submission and the result, as Open PPAP holds them.

use super::workspace::{field, fixed, form, text_arg, text_opt};
use super::*;
use crate::ppap_model::{
    element, requirement_at, ELEMENTS, ELEMENT_TYPE, INCLUDE, LEVELS, PART_TYPE, REASONS, RESULTS,
    STATUSES, SUBMISSION_TYPE,
};
use crate::view_model::{ActionForm, FieldArg, FieldKind};

fn val(row: &Row, name: &str) -> String {
    row.text(name).unwrap_or_default()
}

fn choices(values: &[&str]) -> Vec<(String, String)> {
    values
        .iter()
        .map(|value| ((*value).to_owned(), (*value).to_owned()))
        .collect()
}

impl DemoApp {
    /// The form of the buttons of the PPAP page, or `None` for a button that is not theirs.
    pub fn ppap_form(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        match button {
            "New PPAP part" => Ok(Some(form(
                "New part for PPAP",
                "add-ppap-part",
                vec![
                    text_arg("Part number"),
                    text_opt("Part name", "name", true),
                    text_opt("Customer", "customer", false),
                    text_opt("Supplier", "supplier", false),
                    text_opt("Supplier code", "supplier-code", false),
                ],
            ))),
            "New submission" => {
                let parts = rows(&self.query_quality(PART_TYPE, None, None)?);
                let part = select
                    .and_then(|id| self.part_of(id).ok())
                    .or_else(|| parts.first().map(|part| part.id.clone()))
                    .ok_or("There is no part yet: add a PPAP part first")?;
                let reasons = REASONS
                    .iter()
                    .map(|reason| ((*reason).to_owned(), (*reason).to_owned()))
                    .collect();
                Ok(Some(form(
                    &format!("New PPAP submission for {part}"),
                    "add-ppap-submission",
                    vec![
                        fixed(&part),
                        field(
                            "Level",
                            FieldArg::Option("level"),
                            FieldKind::Choice(choices(&LEVELS)),
                            "3",
                            true,
                        ),
                        text_opt("Revision", "revision", false),
                        field(
                            "Reason",
                            FieldArg::Option("reason"),
                            FieldKind::Choice(reasons),
                            "Initial submission",
                            true,
                        ),
                    ],
                )))
            }
            "Set element" => {
                let id = self.element_of(select)?;
                Ok(Some(form(
                    &format!("Set element {id}"),
                    "set-ppap-element",
                    vec![
                        fixed(&id),
                        field(
                            "Requirement",
                            FieldArg::Option("status"),
                            FieldKind::Choice(choices(&STATUSES)),
                            "",
                            false,
                        ),
                        field(
                            "In the submission",
                            FieldArg::Option("include"),
                            FieldKind::Choice(choices(&INCLUDE)),
                            "",
                            false,
                        ),
                        text_opt("Document (file name or address)", "file", false),
                        text_opt("Notes", "notes", false),
                    ],
                )))
            }
            "Submission result" => {
                let all = rows(&self.query_quality(SUBMISSION_TYPE, None, None)?);
                let id = select
                    .filter(|id| all.iter().any(|row| row.id == *id))
                    .or_else(|| all.first().map(|row| row.id.as_str()))
                    .ok_or("There is no submission yet")?
                    .to_owned();
                Ok(Some(form(
                    &format!("Result of {id}"),
                    "set-ppap-result",
                    vec![
                        fixed(&id),
                        field(
                            "Result",
                            FieldArg::Positional,
                            FieldKind::Choice(choices(&RESULTS)),
                            "approved",
                            true,
                        ),
                    ],
                )))
            }
            _ => Ok(None),
        }
    }

    /// The part a selection is, or the part of the submission it is.
    fn part_of(&self, id: &str) -> Result<String, String> {
        if self.fetch_quality(PART_TYPE, id).is_ok() {
            return Ok(id.to_owned());
        }
        self.fetch_quality(SUBMISSION_TYPE, id)
            .ok()
            .and_then(|submission| submission.text("part"))
            .ok_or_else(|| format!("{id} is not a part or a submission"))
    }

    /// The element a selection is.
    fn element_of(&self, select: Option<&str>) -> Result<String, String> {
        let id = select.ok_or("Pick an element of a submission first")?;
        self.fetch_quality(ELEMENT_TYPE, id)
            .map(|row| row.id)
            .map_err(|_| format!("{id} is not an element of a submission: pick one of its rows"))
    }

    pub(in crate::scenario) fn add_ppap_part_inner(
        &mut self,
        number: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let number = number.trim();
        if number.is_empty() {
            return Err("the part number must not be empty".to_owned());
        }
        let options = options(args, &["name", "customer", "supplier", "supplier-code"])?;
        let name = options
            .get("name")
            .map(|name| name.trim())
            .filter(|n| !n.is_empty());
        let name = name.ok_or("--name is required")?;
        let customer = options.get("customer").map_or("", |c| c.trim());
        let existing = rows(&self.query_quality(PART_TYPE, None, None)?);
        if let Some(same) = existing.iter().find(|part| {
            part.text("part_number")
                .is_some_and(|known| known.eq_ignore_ascii_case(number))
                && val(part, "customer").eq_ignore_ascii_case(customer)
        }) {
            return Err(format!(
                "a part with number {number} already exists for customer '{customer}': {}",
                same.id
            ));
        }
        let mut properties = BTreeMap::from([
            ("part_number".to_owned(), text_value(number)),
            ("part_name".to_owned(), text_value(name)),
        ]);
        for (option, property) in [
            ("customer", "customer"),
            ("supplier", "supplier_name"),
            ("supplier-code", "supplier_code"),
        ] {
            if let Some(value) = options.get(option).filter(|v| !v.trim().is_empty()) {
                properties.insert(property.to_owned(), text_value(value.trim()));
            }
        }
        let id = self.create_quality_object(
            PART_TYPE,
            properties,
            BTreeSet::new(),
            format!("PPAP part {number}"),
        )?;
        Ok(format!("created {PART_TYPE} {id}: {number} {name}"))
    }

    /// A submission of a part at a level; its 18 elements start as the level asks.
    pub(in crate::scenario) fn add_ppap_submission_inner(
        &mut self,
        part_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        self.fetch_quality(PART_TYPE, part_id)
            .map_err(|_| format!("{part_id} is not a PPAP part"))?;
        let options = options(args, &["level", "revision", "reason"])?;
        let level = options.get("level").map_or("3", String::as_str);
        if !LEVELS.contains(&level) {
            return Err(format!("--level must be one of 1, 2, 3, 4, 5, got {level}"));
        }
        let revision = options.get("revision").map_or("A", |r| r.trim());
        let revision = if revision.is_empty() { "A" } else { revision };
        let reason = options.get("reason").map_or(REASONS[0], |r| r.trim());
        if !REASONS.contains(&reason) {
            return Err(format!("--reason must be one of: {}", REASONS.join("; ")));
        }
        let submissions = rows(&self.query_quality(SUBMISSION_TYPE, None, None)?);
        if submissions.iter().any(|row| {
            row.text("part").as_deref() == Some(part_id)
                && val(row, "level") == level
                && val(row, "revision").eq_ignore_ascii_case(revision)
        }) {
            return Err(format!(
                "{part_id} already has a level {level} submission, revision {revision}"
            ));
        }
        let id = self.create_quality_object(
            SUBMISSION_TYPE,
            BTreeMap::from([
                ("part".to_owned(), reference_value(part_id)),
                (
                    "level".to_owned(),
                    PropertyValue::EnumValue(level.to_owned()),
                ),
                ("revision".to_owned(), text_value(revision)),
                ("reason".to_owned(), text_value(reason)),
                (
                    "result".to_owned(),
                    PropertyValue::EnumValue("approved".to_owned()),
                ),
            ]),
            BTreeSet::new(),
            format!("PPAP submission of {part_id}, level {level}"),
        )?;
        for element in &ELEMENTS {
            let status = requirement_at(element, level).value();
            self.create_quality_object(
                ELEMENT_TYPE,
                BTreeMap::from([
                    ("submission".to_owned(), reference_value(id.as_str())),
                    ("element".to_owned(), text_value(element.key)),
                    (
                        "status".to_owned(),
                        PropertyValue::EnumValue(status.to_owned()),
                    ),
                    (
                        "include".to_owned(),
                        PropertyValue::EnumValue(
                            if matches!(status, "submit" | "customer") {
                                "yes"
                            } else {
                                "no"
                            }
                            .to_owned(),
                        ),
                    ),
                ]),
                BTreeSet::new(),
                format!("PPAP element {} of {id}", element.number),
            )?;
        }
        Ok(format!(
            "created {SUBMISSION_TYPE} {id}: part {part_id}, level {level}, revision {revision}, with 18 elements"
        ))
    }

    pub(in crate::scenario) fn set_ppap_element_inner(
        &mut self,
        element_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let row = self
            .fetch_quality(ELEMENT_TYPE, element_id)
            .map_err(|_| format!("{element_id} is not a PPAP element"))?;
        let options = options(args, &["status", "include", "file", "notes"])?;
        if options.is_empty() {
            return Err("give at least one of --status, --include, --file, --notes".to_owned());
        }
        let mut changes = ObjectChanges::default();
        let mut told = Vec::new();
        for (name, allowed) in [("status", &STATUSES[..]), ("include", &INCLUDE[..])] {
            if let Some(value) = options.get(name) {
                if !allowed.contains(&value.as_str()) {
                    return Err(format!(
                        "--{name} must be one of {}, got {value}",
                        allowed.join(", ")
                    ));
                }
                changes.property_changes.insert(
                    name.to_owned(),
                    PropertyChange::Set(PropertyValue::EnumValue(value.clone())),
                );
                told.push(format!("{name}={value}"));
            }
        }
        for name in ["file", "notes"] {
            if let Some(value) = options.get(name) {
                let value = value.trim();
                changes.property_changes.insert(
                    name.to_owned(),
                    if value.is_empty() {
                        PropertyChange::Remove
                    } else {
                        PropertyChange::Set(text_value(value))
                    },
                );
                told.push(format!("{name}={value}"));
            }
        }
        let label = element(&val(&row, "element")).map_or("element", |e| e.name);
        self.update_quality_object(
            &ObjectId::new(element_id),
            changes,
            "ppap.element.set",
            format!("{label}: before"),
            told.join(", "),
        )?;
        Ok(format!("{element_id} ({label}): {}", told.join(", ")))
    }

    pub(in crate::scenario) fn set_ppap_result_inner(
        &mut self,
        submission_id: &str,
        result: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let row = self
            .fetch_quality(SUBMISSION_TYPE, submission_id)
            .map_err(|_| format!("{submission_id} is not a PPAP submission"))?;
        if !RESULTS.contains(&result) {
            return Err(format!(
                "the result must be one of {}, got {result}",
                RESULTS.join(", ")
            ));
        }
        let old = val(&row, "result");
        if old == result {
            return Err(format!("{submission_id} is already {result}"));
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "result".to_owned(),
            PropertyChange::Set(PropertyValue::EnumValue(result.to_owned())),
        );
        self.update_quality_object(
            &ObjectId::new(submission_id),
            changes,
            "ppap.submission.result",
            format!("result={old}"),
            format!("result={result}"),
        )?;
        Ok(format!("{submission_id}: {old} > {result}"))
    }
}
