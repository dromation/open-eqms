//! The failure catalog (demo content, `catalog_model`): adding a failure pattern to the library
//! of an area. A pattern is told once: the failure, what it causes, its usual cause and
//! severity; the same failure is never entered twice in one area.

use super::workspace::{field, fixed, form, text_arg, text_opt};
use super::*;
use crate::catalog_model::{area_values, FAILURE_PATTERN_TYPE};
use crate::fmea_model::{EFFECT_LEVELS, FAILURE_MODE_TYPE};
use crate::quality_model::ASSIGNMENT_TYPE;
use crate::view_model::{ActionForm, FieldArg, FieldKind};

fn val(row: &Row, name: &str) -> String {
    row.text(name).unwrap_or_default()
}

impl DemoApp {
    /// The form of the button of the catalog pages, or `None` for a button that is not theirs.
    pub fn catalog_form(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        if button == "Use in FMEA" {
            let id = select.ok_or("There is no failure pattern yet, or none is picked")?;
            let pattern = self
                .fetch_quality(FAILURE_PATTERN_TYPE, id)
                .map_err(|_| format!("{id} is not a failure pattern: pick another row"))?;
            let view = self.load_quality_view()?;
            let assignments = view
                .assignments
                .iter()
                .filter(|assignment| assignment.text("ended_at").is_none())
                .map(|assignment| {
                    (
                        assignment.id.clone(),
                        format!(
                            "{} {}",
                            assignment.id,
                            view.assignment_label(&assignment.id)
                        ),
                    )
                })
                .collect::<Vec<_>>();
            if assignments.is_empty() {
                return Err(
                    "There is no characteristic on a part or process to analyse yet: \
                            add an item first"
                        .to_owned(),
                );
            }
            let levels = EFFECT_LEVELS
                .iter()
                .map(|level| ((*level).to_owned(), (*level).to_owned()))
                .collect();
            return Ok(Some(form(
                &format!(
                    "Use {id} in an FMEA: {}",
                    pattern.text("mode").unwrap_or_default()
                ),
                "use-catalog-failure",
                vec![
                    fixed(id),
                    field(
                        "Analyse it for",
                        FieldArg::Positional,
                        FieldKind::Choice(assignments),
                        "",
                        true,
                    ),
                    field(
                        "Where the effect shows",
                        FieldArg::Option("effect-level"),
                        FieldKind::Choice(levels),
                        "local",
                        true,
                    ),
                ],
            )));
        }
        if button == "Correct pattern" {
            let id = select.ok_or("Pick the failure pattern to correct first")?;
            let pattern = self
                .fetch_quality(FAILURE_PATTERN_TYPE, id)
                .map_err(|_| format!("{id} is not a failure pattern: pick another row"))?;
            let said = |label: &str, name: &'static str, value: String| {
                field(
                    label,
                    FieldArg::Option(name),
                    FieldKind::Text,
                    &value,
                    false,
                )
            };
            return Ok(Some(form(
                &format!("Correct failure pattern {id}"),
                "set-catalog-failure",
                vec![
                    fixed(id),
                    said("Failure mode", "mode", val(&pattern, "mode")),
                    said("What it causes (effect)", "effect", val(&pattern, "effect")),
                    said("Usual cause", "cause", val(&pattern, "cause")),
                    said(
                        "Usual severity (1-10)",
                        "severity",
                        pattern
                            .number("severity")
                            .map_or_else(String::new, |number| number.to_string()),
                    ),
                ],
            )));
        }
        if button != "New catalog failure" {
            return Ok(None);
        }
        let areas = area_values()
            .into_iter()
            .map(|area| {
                (
                    area.to_owned(),
                    crate::catalog_model::area_name(area).to_owned(),
                )
            })
            .collect();
        Ok(Some(form(
            "New failure for the catalog",
            "add-catalog-failure",
            vec![
                field(
                    "Area",
                    FieldArg::Positional,
                    FieldKind::Choice(areas),
                    "",
                    true,
                ),
                text_arg("Failure mode"),
                text_opt("What it causes (effect)", "effect", true),
                text_opt("Usual cause", "cause", false),
                text_opt("Usual severity (1-10)", "severity", true),
            ],
        )))
    }

    /// Writes over what a catalog failure says. The lines taken from it keep their own words:
    /// an analysis is not changed behind the back of the team that made it.
    pub(in crate::scenario) fn set_catalog_failure_inner(
        &mut self,
        pattern_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let pattern = self
            .fetch_quality(FAILURE_PATTERN_TYPE, pattern_id)
            .map_err(|_| format!("{pattern_id} is not a failure pattern"))?;
        let given = options(args, &["mode", "effect", "cause", "severity"])?;
        let mut changes = ObjectChanges::default();
        let (mut before, mut after) = (Vec::new(), Vec::new());
        for name in ["mode", "effect", "cause"] {
            let Some(new) = given.get(name).map(|new| new.trim()) else {
                continue;
            };
            let old = val(&pattern, name);
            let change = if new == "-" && name == "cause" {
                if old.is_empty() {
                    continue;
                }
                PropertyChange::Remove
            } else if new.is_empty() || new == "-" {
                return Err(format!("--{name} cannot be taken away"));
            } else if new == old {
                continue;
            } else {
                PropertyChange::Set(text_value(new))
            };
            if name == "mode" {
                let area = val(&pattern, "area");
                let same = rows(&self.query_quality(FAILURE_PATTERN_TYPE, None, None)?)
                    .into_iter()
                    .find(|other| {
                        other.id != pattern_id
                            && val(other, "area") == area
                            && val(other, "mode").eq_ignore_ascii_case(new)
                    });
                if let Some(same) = same {
                    return Err(format!(
                        "{new} is already in the catalog of {area} as {}",
                        same.id
                    ));
                }
            }
            before.push(format!("{name}={old}"));
            after.push(format!("{name}={new}"));
            changes.property_changes.insert(name.to_owned(), change);
        }
        if let Some(new) = given.get("severity") {
            let severity = new
                .parse::<u8>()
                .ok()
                .filter(|severity| (1..=10).contains(severity))
                .ok_or("--severity must be a whole number from 1 to 10")?;
            let old = pattern.number("severity").unwrap_or_default();
            if f64::from(severity) != old {
                before.push(format!("severity={old}"));
                after.push(format!("severity={severity}"));
                changes.property_changes.insert(
                    "severity".to_owned(),
                    PropertyChange::Set(PropertyValue::Number(f64::from(severity))),
                );
            }
        }
        if before.is_empty() {
            return Err(format!("nothing to change: {pattern_id} says that already"));
        }
        self.update_quality_object(
            &ObjectId::new(pattern_id),
            changes,
            "catalog.corrected",
            before.join(";"),
            after.join(";"),
        )?;
        Ok(format!("{pattern_id}: {}", after.join(", ")))
    }

    /// Takes a failure pattern into the FMEA of a characteristic: a failure mode with the words
    /// and the severity of the pattern, and a link back to it, so the catalog can tell where it
    /// is used. What the analysis then rates and corrects is the analysis's own.
    pub(in crate::scenario) fn use_catalog_failure_inner(
        &mut self,
        pattern_id: &str,
        assignment_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let pattern = self
            .fetch_quality(FAILURE_PATTERN_TYPE, pattern_id)
            .map_err(|_| format!("{pattern_id} is not a failure pattern"))?;
        let options = options(args, &["effect-level"])?;
        let level = match options.get("effect-level") {
            None => "local".to_owned(),
            Some(level) if EFFECT_LEVELS.contains(&level.as_str()) => level.clone(),
            Some(level) => {
                return Err(format!(
                    "--effect-level must be one of {}, got {level}",
                    EFFECT_LEVELS.join(", ")
                ))
            }
        };
        let assignment = self
            .fetch_quality(ASSIGNMENT_TYPE, assignment_id)
            .map_err(|_| format!("{assignment_id} is not an assignment"))?;
        if let Some(ended) = assignment.text("ended_at") {
            return Err(format!(
                "{assignment_id} ended at {ended}; analyse an active assignment"
            ));
        }
        let mode = pattern.text("mode").unwrap_or_default();
        let already = rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?)
            .into_iter()
            .find(|line| {
                line.text("assignment").as_deref() == Some(assignment_id)
                    && line
                        .text("mode")
                        .is_some_and(|known| known.eq_ignore_ascii_case(&mode))
            });
        if let Some(line) = already {
            return Err(format!(
                "{assignment_id} already has failure mode \"{mode}\" ({})",
                line.id
            ));
        }
        let severity = pattern.number("severity").unwrap_or(1.0);
        let id = self.create_quality_object(
            FAILURE_MODE_TYPE,
            BTreeMap::from([
                ("assignment".to_owned(), reference_value(assignment_id)),
                ("mode".to_owned(), text_value(&mode)),
                (
                    "effect".to_owned(),
                    text_value(&pattern.text("effect").unwrap_or_default()),
                ),
                (
                    "effect_level".to_owned(),
                    PropertyValue::EnumValue(level.clone()),
                ),
                ("severity".to_owned(), PropertyValue::Number(severity)),
                ("pattern".to_owned(), reference_value(pattern_id)),
            ]),
            BTreeSet::new(),
            format!("failure mode {mode} on {assignment_id} from {pattern_id}"),
        )?;
        Ok(format!(
            "created {FAILURE_MODE_TYPE} {id}: {mode} on {assignment_id} from {pattern_id} \
             ({level} effect, S{severity:.0})"
        ))
    }

    /// Adds a failure pattern to the catalog of an area.
    pub(in crate::scenario) fn add_catalog_failure_inner(
        &mut self,
        area: &str,
        mode: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        if !area_values().contains(&area) {
            return Err(format!(
                "the area must be one of {}, got {area}",
                area_values().join(", ")
            ));
        }
        let mode = mode.trim();
        if mode.is_empty() {
            return Err("the failure mode must not be empty".to_owned());
        }
        let options = options(args, &["effect", "cause", "severity"])?;
        let effect = options.get("effect").ok_or("--effect is required")?;
        let severity = options
            .get("severity")
            .ok_or("--severity is required")?
            .parse::<u8>()
            .ok()
            .filter(|severity| (1..=10).contains(severity))
            .ok_or("--severity must be a whole number from 1 to 10")?;
        let existing = rows(&self.query_quality(FAILURE_PATTERN_TYPE, None, None)?);
        if let Some(same) = existing.iter().find(|pattern| {
            pattern.text("area").as_deref() == Some(area)
                && pattern
                    .text("mode")
                    .is_some_and(|known| known.eq_ignore_ascii_case(mode))
        }) {
            return Err(format!(
                "{mode} is already in the catalog of {area} as {}",
                same.id
            ));
        }
        let mut properties = BTreeMap::from([
            ("area".to_owned(), PropertyValue::EnumValue(area.to_owned())),
            ("mode".to_owned(), text_value(mode)),
            ("effect".to_owned(), text_value(effect)),
            (
                "severity".to_owned(),
                PropertyValue::Number(f64::from(severity)),
            ),
        ]);
        if let Some(cause) = options.get("cause") {
            properties.insert("cause".to_owned(), text_value(cause));
        }
        let id = self.create_quality_object(
            FAILURE_PATTERN_TYPE,
            properties,
            BTreeSet::new(),
            format!("catalog failure {mode}"),
        )?;
        Ok(format!(
            "created {FAILURE_PATTERN_TYPE} {id}: {mode} ({area}, severity {severity})"
        ))
    }
}
