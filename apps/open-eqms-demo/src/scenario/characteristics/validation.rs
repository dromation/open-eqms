//! The validation trajectory (demo content, `validation_model`): adding a validation test and
//! moving it through the stages of the life of a product, as in the Open FMEA HTML application.

use super::workspace::{field, fixed, form, text_arg, text_opt};
use super::*;
use crate::fmea_model::{FAILURE_CAUSE_TYPE, FAILURE_MODE_TYPE};
use crate::validation_model::{state_name, STAGES, STAGE_STATES, TEST_KINDS, VALIDATION_TEST_TYPE};
use crate::view_model::{ActionForm, FieldArg, FieldKind};

fn is_date(text: &str) -> bool {
    let parts = text.split('-').collect::<Vec<_>>();
    parts.len() == 3
        && parts[0].len() == 4
        && parts[1].len() == 2
        && parts[2].len() == 2
        && parts
            .iter()
            .all(|part| part.chars().all(|c| c.is_ascii_digit()))
}

impl DemoApp {
    /// The form of the buttons of the validation page, or `None` for a button that is not theirs.
    pub fn validation_form(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        match button {
            "New validation test" => {
                let kinds = TEST_KINDS
                    .iter()
                    .map(|kind| ((*kind).to_owned(), (*kind).to_owned()))
                    .collect();
                Ok(Some(form(
                    "New validation test",
                    "add-validation-test",
                    vec![
                        text_arg("Name of the test"),
                        field(
                            "Kind of test",
                            FieldArg::Option("kind"),
                            FieldKind::Choice(kinds),
                            "functional",
                            true,
                        ),
                        text_opt("FMEA lines it proves (ids, comma between)", "linked", false),
                        text_opt("Owner", "owner", false),
                        text_opt("Due (YYYY-MM-DD)", "due", false),
                    ],
                )))
            }
            "Set stage" => {
                let all = rows(&self.query_quality(VALIDATION_TEST_TYPE, None, None)?);
                let id = select
                    .filter(|id| all.iter().any(|test| test.id == *id))
                    .or_else(|| all.first().map(|test| test.id.as_str()))
                    .ok_or("There is no validation test yet: add one first")?
                    .to_owned();
                let stages = STAGES
                    .iter()
                    .map(|(stage, name)| ((*stage).to_owned(), (*name).to_owned()))
                    .collect();
                let states = STAGE_STATES
                    .iter()
                    .map(|state| ((*state).to_owned(), state_name(state).to_owned()))
                    .collect();
                Ok(Some(form(
                    &format!("Set a stage of {id}"),
                    "set-validation-stage",
                    vec![
                        fixed(&id),
                        field(
                            "Stage",
                            FieldArg::Positional,
                            FieldKind::Choice(stages),
                            "",
                            true,
                        ),
                        field(
                            "State",
                            FieldArg::Positional,
                            FieldKind::Choice(states),
                            "completed",
                            true,
                        ),
                    ],
                )))
            }
            _ => Ok(None),
        }
    }

    /// Adds a validation test, every stage not started.
    pub(in crate::scenario) fn add_validation_test_inner(
        &mut self,
        name: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let name = name.trim();
        if name.is_empty() {
            return Err("the name of the test must not be empty".to_owned());
        }
        let options = options(args, &["kind", "linked", "owner", "due"])?;
        let kind = options.get("kind").map_or("functional", String::as_str);
        if !TEST_KINDS.contains(&kind) {
            return Err(format!(
                "--kind must be one of {}, got {kind}",
                TEST_KINDS.join(", ")
            ));
        }
        if let Some(due) = options.get("due") {
            if !is_date(due) {
                return Err(format!("--due must be a date YYYY-MM-DD, got {due}"));
            }
        }
        if let Some(same) = self.named(VALIDATION_TEST_TYPE, "name", name)?.first() {
            return Err(format!("{name} is already a validation test: {}", same.id));
        }
        let mut linked = Vec::new();
        if let Some(list) = options.get("linked") {
            let modes = rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?);
            let causes = rows(&self.query_quality(FAILURE_CAUSE_TYPE, None, None)?);
            for id in list.split(',').map(str::trim).filter(|id| !id.is_empty()) {
                if !modes.iter().chain(&causes).any(|line| line.id == id) {
                    return Err(format!("{id} is not a failure mode or a failure cause"));
                }
                if !linked.contains(&id) {
                    linked.push(id);
                }
            }
        }
        let mut properties = BTreeMap::from([
            ("name".to_owned(), text_value(name)),
            ("kind".to_owned(), PropertyValue::EnumValue(kind.to_owned())),
        ]);
        for (stage, _) in STAGES {
            properties.insert(
                stage.to_owned(),
                PropertyValue::EnumValue("not_started".to_owned()),
            );
        }
        if !linked.is_empty() {
            properties.insert("linked".to_owned(), text_value(&linked.join(", ")));
        }
        for key in ["owner", "due"] {
            if let Some(value) = options.get(key).filter(|value| !value.trim().is_empty()) {
                properties.insert(key.to_owned(), text_value(value.trim()));
            }
        }
        let id = self.create_quality_object(
            VALIDATION_TEST_TYPE,
            properties,
            BTreeSet::new(),
            format!("validation test {name}"),
        )?;
        Ok(format!(
            "created {VALIDATION_TEST_TYPE} {id}: {name} ({kind}, {} lines linked)",
            linked.len()
        ))
    }

    /// Sets the state of one stage of a validation test.
    pub(in crate::scenario) fn set_validation_stage_inner(
        &mut self,
        test_id: &str,
        stage: &str,
        state: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let test = self
            .fetch_quality(VALIDATION_TEST_TYPE, test_id)
            .map_err(|_| format!("{test_id} is not a validation test"))?;
        if !STAGES.iter().any(|(known, _)| *known == stage) {
            return Err(format!(
                "the stage must be one of {}, got {stage}",
                STAGES.map(|(known, _)| known).join(", ")
            ));
        }
        if !STAGE_STATES.contains(&state) {
            return Err(format!(
                "the state must be one of {}, got {state}",
                STAGE_STATES.join(", ")
            ));
        }
        let old = test.text(stage).unwrap_or_default();
        if old == state {
            return Err(format!("{stage} of {test_id} is already {state}"));
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            stage.to_owned(),
            PropertyChange::Set(PropertyValue::EnumValue(state.to_owned())),
        );
        self.update_quality_object(
            &ObjectId::new(test_id),
            changes,
            "validation.test.stage",
            format!("{stage}={old}"),
            format!("{stage}={state}"),
        )?;
        Ok(format!("{test_id}: {stage} {old} > {state}"))
    }
}
