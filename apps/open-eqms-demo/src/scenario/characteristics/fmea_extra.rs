//! Functions and poka-yoke of the FMEA (demo content, `fmea_model`), as Open FMEA holds them.

use super::workspace::{field, fixed, form, text_arg, text_opt};
use super::*;
use crate::fmea_model::{
    FAILURE_CAUSE_TYPE, FAILURE_MODE_TYPE, FUNCTION_STATUSES, FUNCTION_TYPE, POKA_YOKE_KINDS,
    POKA_YOKE_STATUSES, POKA_YOKE_TYPE,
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
    pub fn fmea_extra_form(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        match button {
            "New function" => Ok(Some(form(
                "New function",
                "add-function",
                vec![
                    text_arg("What it does"),
                    text_opt("Design element or process step", "element", false),
                ],
            ))),
            "Function status" => {
                let all = rows(&self.query_quality(FUNCTION_TYPE, None, None)?);
                let id = select
                    .filter(|id| all.iter().any(|row| row.id == *id))
                    .or_else(|| all.first().map(|row| row.id.as_str()))
                    .ok_or("There is no function yet")?
                    .to_owned();
                Ok(Some(form(
                    &format!("Status of function {id}"),
                    "set-function-status",
                    vec![
                        fixed(&id),
                        field(
                            "Status",
                            FieldArg::Positional,
                            FieldKind::Choice(choices(&FUNCTION_STATUSES)),
                            "retired",
                            true,
                        ),
                    ],
                )))
            }
            "New poka-yoke" => {
                let modes = rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?)
                    .iter()
                    .map(|mode| {
                        (
                            mode.id.clone(),
                            format!("{} {}", mode.id, val(mode, "mode")),
                        )
                    })
                    .collect::<Vec<_>>();
                if modes.is_empty() {
                    return Err(
                        "There is no failure mode yet: add one to the FMEA first".to_owned()
                    );
                }
                let preset = select
                    .filter(|id| modes.iter().any(|(known, _)| known == id))
                    .unwrap_or_default();
                Ok(Some(form(
                    "New poka-yoke",
                    "add-poka-yoke",
                    vec![
                        field(
                            "Against failure mode",
                            FieldArg::Positional,
                            FieldKind::Choice(modes),
                            preset,
                            true,
                        ),
                        text_arg("Name"),
                        field(
                            "Kind",
                            FieldArg::Option("kind"),
                            FieldKind::Choice(choices(&POKA_YOKE_KINDS)),
                            "prevention",
                            true,
                        ),
                        text_opt("Mechanism", "mechanism", true),
                        text_opt("Reaction", "reaction", true),
                        text_opt("Cause it stops (id, optional)", "cause", false),
                        text_opt("Effectiveness target % (optional)", "target", false),
                    ],
                )))
            }
            "Poka-yoke status" => {
                let all = rows(&self.query_quality(POKA_YOKE_TYPE, None, None)?);
                let id = select
                    .filter(|id| all.iter().any(|row| row.id == *id))
                    .or_else(|| all.first().map(|row| row.id.as_str()))
                    .ok_or("There is no poka-yoke yet")?
                    .to_owned();
                Ok(Some(form(
                    &format!("Status of poka-yoke {id}"),
                    "set-poka-yoke-status",
                    vec![
                        fixed(&id),
                        field(
                            "Status",
                            FieldArg::Positional,
                            FieldKind::Choice(choices(&POKA_YOKE_STATUSES)),
                            "implemented",
                            true,
                        ),
                    ],
                )))
            }
            _ => Ok(None),
        }
    }

    pub(in crate::scenario) fn add_function_inner(
        &mut self,
        name: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let name = name.trim();
        if name.is_empty() {
            return Err("the function must not be empty".to_owned());
        }
        let options = options(args, &["element"])?;
        let existing = rows(&self.query_quality(FUNCTION_TYPE, None, None)?);
        if let Some(same) = existing
            .iter()
            .find(|row| val(row, "name").eq_ignore_ascii_case(name))
        {
            return Err(format!("{name} is already function {}", same.id));
        }
        let mut properties = BTreeMap::from([
            ("name".to_owned(), text_value(name)),
            (
                "status".to_owned(),
                PropertyValue::EnumValue("active".to_owned()),
            ),
        ]);
        if let Some(element) = options.get("element").filter(|e| !e.trim().is_empty()) {
            properties.insert("element".to_owned(), text_value(element.trim()));
        }
        let id = self.create_quality_object(
            FUNCTION_TYPE,
            properties,
            BTreeSet::new(),
            format!("function {name}"),
        )?;
        Ok(format!("created {FUNCTION_TYPE} {id}: {name}"))
    }

    pub(in crate::scenario) fn set_function_status_inner(
        &mut self,
        id: &str,
        status: &str,
    ) -> Result<String, String> {
        self.set_status_of(FUNCTION_TYPE, "function", id, status, &FUNCTION_STATUSES)
    }

    pub(in crate::scenario) fn set_poka_yoke_status_inner(
        &mut self,
        id: &str,
        status: &str,
    ) -> Result<String, String> {
        self.set_status_of(POKA_YOKE_TYPE, "poka-yoke", id, status, &POKA_YOKE_STATUSES)
    }

    fn set_status_of(
        &mut self,
        type_name: &str,
        what: &str,
        id: &str,
        status: &str,
        allowed: &[&str],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let row = self
            .fetch_quality(type_name, id)
            .map_err(|_| format!("{id} is not a {what}"))?;
        if !allowed.contains(&status) {
            return Err(format!(
                "the status must be one of {}, got {status}",
                allowed.join(", ")
            ));
        }
        let old = val(&row, "status");
        if old == status {
            return Err(format!("{id} is already {status}"));
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "status".to_owned(),
            PropertyChange::Set(PropertyValue::EnumValue(status.to_owned())),
        );
        self.update_quality_object(
            &ObjectId::new(id),
            changes,
            "quality.status",
            format!("status={old}"),
            format!("status={status}"),
        )?;
        Ok(format!("{id}: {old} > {status}"))
    }

    pub(in crate::scenario) fn add_poka_yoke_inner(
        &mut self,
        mode_id: &str,
        name: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let mode = self
            .fetch_quality(FAILURE_MODE_TYPE, mode_id)
            .map_err(|_| format!("{mode_id} is not a failure mode"))?;
        let name = name.trim();
        if name.is_empty() {
            return Err("the name must not be empty".to_owned());
        }
        let options = options(args, &["kind", "mechanism", "reaction", "cause", "target"])?;
        let required = |key: &str| {
            options
                .get(key)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
                .ok_or(format!("--{key} is required"))
        };
        let mechanism = required("mechanism")?;
        let reaction = required("reaction")?;
        let kind = options.get("kind").map_or("prevention", String::as_str);
        if !POKA_YOKE_KINDS.contains(&kind) {
            return Err(format!(
                "--kind must be one of {}, got {kind}",
                POKA_YOKE_KINDS.join(", ")
            ));
        }
        let target = match options.get("target").filter(|t| !t.is_empty()) {
            Some(target) => Some(
                target
                    .parse::<f64>()
                    .ok()
                    .filter(|value| (0.0..=100.0).contains(value))
                    .ok_or("--target must be a number from 0 to 100")?,
            ),
            None => None,
        };
        if let Some(cause) = options.get("cause").filter(|c| !c.is_empty()) {
            let found = self
                .fetch_quality(FAILURE_CAUSE_TYPE, cause)
                .map_err(|_| format!("{cause} is not a failure cause"))?;
            if val(&found, "failure_mode") != mode_id {
                return Err(format!(
                    "{cause} is a cause of another failure mode, not of {mode_id}"
                ));
            }
        }
        let existing = rows(&self.query_quality(POKA_YOKE_TYPE, None, None)?);
        if existing.iter().any(|row| {
            val(row, "failure_mode") == mode_id && val(row, "name").eq_ignore_ascii_case(name)
        }) {
            return Err(format!("{name} is already a poka-yoke against {mode_id}"));
        }
        let mut properties = BTreeMap::from([
            ("failure_mode".to_owned(), reference_value(mode_id)),
            ("name".to_owned(), text_value(name)),
            ("kind".to_owned(), PropertyValue::EnumValue(kind.to_owned())),
            ("mechanism".to_owned(), text_value(&mechanism)),
            ("reaction".to_owned(), text_value(&reaction)),
            (
                "status".to_owned(),
                PropertyValue::EnumValue("proposed".to_owned()),
            ),
        ]);
        if let Some(cause) = options.get("cause").filter(|c| !c.is_empty()) {
            properties.insert("cause".to_owned(), reference_value(cause));
        }
        if let Some(target) = target {
            properties.insert("target".to_owned(), PropertyValue::Number(target));
        }
        let id = self.create_quality_object(
            POKA_YOKE_TYPE,
            properties,
            BTreeSet::new(),
            format!("poka-yoke {name} against {}", val(&mode, "mode")),
        )?;
        Ok(format!(
            "created {POKA_YOKE_TYPE} {id}: {name} ({kind}) against {mode_id}"
        ))
    }
}
