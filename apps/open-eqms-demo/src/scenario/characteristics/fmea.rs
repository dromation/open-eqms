//! Process FMEA for the characteristics model (demo content), following the owner's Open
//! FMEA HTML version (see `fmea_model`).
//!
//! Failure modes hang on assignments (a characteristic of a subject not being met);
//! failure causes hang on failure modes; actions hang on causes. A cause can name the
//! Control Plan control that detects it, which ties the PFMEA to the Control Plan.
//! RPN and Action Priority are computed when the FMEA is shown, never stored, so they
//! always match the ratings. The initial RPN comes from the history library: it is the
//! rating the line had when it was first recorded.
//!
//! `show-fmea` is a derived view read through the Query Engine. Its findings are
//! deterministic statements, not scores.

use super::*;
use crate::fmea_model::{
    action_priority, parse_rating, rpn, rpn_level, ACTION_PRIORITY_SOURCE, ACTION_STATUSES,
    ACTION_TYPE, ACTION_TYPES, CAUSE_STATUSES, CAUSE_TYPES, EFFECT_LEVELS, FAILURE_CAUSE_TYPE,
    FAILURE_MODE_TYPE,
};
use crate::quality_model::CONTROL_TYPE;

/// Significance classes that must have at least one failure mode analysed.
const NEEDS_ANALYSIS: [&str; 4] = ["legal", "safety", "special", "critical"];

/// Action statuses that still count as a response to a risk.
const LIVE_ACTION: [&str; 4] = ["open", "in_progress", "completed", "closed"];

impl DemoApp {
    pub(in crate::scenario) fn add_failure_mode_inner(
        &mut self,
        assignment_id: &str,
        mode: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["effect", "effect-level", "severity"])?;
        let effect = options
            .get("effect")
            .cloned()
            .ok_or("--effect is required")?;
        let effect_level = required_choice(&options, "effect-level", &EFFECT_LEVELS)?;
        let severity = rating_option(&options, "severity")?;
        let assignment = self.fetch_quality(ASSIGNMENT_TYPE, assignment_id)?;
        if let Some(ended) = assignment.text("ended_at") {
            return Err(format!(
                "{assignment_id} ended at {ended}; analyse an active assignment"
            ));
        }
        let existing = rows(&self.query_quality(
            FAILURE_MODE_TYPE,
            None,
            Some(Predicate::And(vec![
                equals("assignment", reference_value(assignment_id)),
                equals("mode", text_value(mode)),
            ])),
        )?);
        if let Some(duplicate) = existing.first() {
            return Err(format!(
                "{assignment_id} already has failure mode \"{mode}\" ({})",
                duplicate.id
            ));
        }
        let id = self.create_quality_object(
            FAILURE_MODE_TYPE,
            BTreeMap::from([
                ("assignment".to_owned(), reference_value(assignment_id)),
                ("mode".to_owned(), text_value(mode)),
                ("effect".to_owned(), text_value(&effect)),
                (
                    "effect_level".to_owned(),
                    PropertyValue::EnumValue(effect_level.clone()),
                ),
                (
                    "severity".to_owned(),
                    PropertyValue::Number(f64::from(severity)),
                ),
            ]),
            BTreeSet::new(),
            format!("failure mode {mode} on {assignment_id}"),
        )?;
        Ok(format!(
            "created {FAILURE_MODE_TYPE} {id}: {mode} on {assignment_id} ({effect_level} effect, S{severity})"
        ))
    }

    pub(in crate::scenario) fn add_failure_cause_inner(
        &mut self,
        failure_mode_id: &str,
        cause: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "type",
                "occurrence",
                "detection",
                "prevention",
                "detection-control",
            ],
        )?;
        let cause_type = required_choice(&options, "type", &CAUSE_TYPES)?;
        let occurrence = rating_option(&options, "occurrence")?;
        let detection = rating_option(&options, "detection")?;
        let failure_mode = self.fetch_quality(FAILURE_MODE_TYPE, failure_mode_id)?;
        let existing = rows(&self.query_quality(
            FAILURE_CAUSE_TYPE,
            None,
            Some(Predicate::And(vec![
                equals("failure_mode", reference_value(failure_mode_id)),
                equals("cause", text_value(cause)),
            ])),
        )?);
        if let Some(duplicate) = existing.first() {
            return Err(format!(
                "{failure_mode_id} already has cause \"{cause}\" ({})",
                duplicate.id
            ));
        }
        let mut properties = BTreeMap::from([
            ("failure_mode".to_owned(), reference_value(failure_mode_id)),
            ("cause".to_owned(), text_value(cause)),
            (
                "cause_type".to_owned(),
                PropertyValue::EnumValue(cause_type),
            ),
            (
                "occurrence".to_owned(),
                PropertyValue::Number(f64::from(occurrence)),
            ),
            (
                "detection".to_owned(),
                PropertyValue::Number(f64::from(detection)),
            ),
            (
                "status".to_owned(),
                PropertyValue::EnumValue("open".to_owned()),
            ),
        ]);
        if let Some(prevention) = options.get("prevention") {
            properties.insert("prevention".to_owned(), text_value(prevention));
        }
        if let Some(control) = options.get("detection-control") {
            self.check_detection_control(control, &failure_mode)?;
            properties.insert("detection_control".to_owned(), reference_value(control));
        }
        let severity = rating_of(&failure_mode, "severity");
        let id = self.create_quality_object(
            FAILURE_CAUSE_TYPE,
            properties,
            BTreeSet::new(),
            format!("failure cause {cause} of {failure_mode_id}"),
        )?;
        Ok(format!(
            "created {FAILURE_CAUSE_TYPE} {id}: {cause} ({})",
            risk_text(severity, occurrence, detection)
        ))
    }

    /// Re-rates a cause, links its detection control or changes its status. The history
    /// keeps every earlier rating, so the initial RPN stays visible next to the current one.
    pub(in crate::scenario) fn rate_failure_cause_inner(
        &mut self,
        cause_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &["occurrence", "detection", "detection-control", "status"],
        )?;
        if options.is_empty() {
            return Err(
                "give at least one of --occurrence, --detection, --detection-control, --status"
                    .to_owned(),
            );
        }
        let cause = self.fetch_quality(FAILURE_CAUSE_TYPE, cause_id)?;
        let failure_mode = self.fetch_quality(
            FAILURE_MODE_TYPE,
            &cause.text("failure_mode").unwrap_or_default(),
        )?;
        let mut changes = ObjectChanges::default();
        let mut new_values = Vec::new();
        for name in ["occurrence", "detection"] {
            if options.contains_key(name) {
                let rating = rating_option(&options, name)?;
                changes.property_changes.insert(
                    name.to_owned(),
                    PropertyChange::Set(PropertyValue::Number(f64::from(rating))),
                );
                new_values.push(format!("{name}={rating}"));
            }
        }
        if let Some(control) = options.get("detection-control") {
            self.check_detection_control(control, &failure_mode)?;
            changes.property_changes.insert(
                "detection_control".to_owned(),
                PropertyChange::Set(reference_value(control)),
            );
            new_values.push(format!("detection_control={control}"));
        }
        if let Some(status) = choose(&options, "status", &CAUSE_STATUSES, None)? {
            changes.property_changes.insert(
                "status".to_owned(),
                PropertyChange::Set(PropertyValue::EnumValue(status.clone())),
            );
            new_values.push(format!("status={status}"));
        }
        let severity = rating_of(&failure_mode, "severity");
        let (old_occurrence, old_detection) = (
            rating_of(&cause, "occurrence"),
            rating_of(&cause, "detection"),
        );
        self.update_quality_object(
            &ObjectId::new(cause_id),
            changes,
            "quality.failure_cause.rated",
            format!("occurrence={old_occurrence};detection={old_detection}"),
            new_values.join(";"),
        )?;
        let updated = self.fetch_quality(FAILURE_CAUSE_TYPE, cause_id)?;
        Ok(format!(
            "rated {cause_id}: {} (was {})",
            risk_text(
                severity,
                rating_of(&updated, "occurrence"),
                rating_of(&updated, "detection")
            ),
            risk_text(severity, old_occurrence, old_detection)
        ))
    }

    pub(in crate::scenario) fn add_action_inner(
        &mut self,
        cause_id: &str,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["type", "responsible", "due"])?;
        let action_type = required_choice(&options, "type", &ACTION_TYPES)?;
        let responsible = options
            .get("responsible")
            .cloned()
            .ok_or("--responsible is required")?;
        let due = options.get("due").cloned().ok_or("--due is required")?;
        if !is_calendar_date(&due) {
            return Err(format!("--due must be a date YYYY-MM-DD, got {due}"));
        }
        let cause = self.fetch_quality(FAILURE_CAUSE_TYPE, cause_id)?;
        if cause.text("status").as_deref() == Some("closed") {
            return Err(format!(
                "{cause_id} is closed; reopen it before adding an action"
            ));
        }
        let id = self.create_quality_object(
            ACTION_TYPE,
            BTreeMap::from([
                ("cause".to_owned(), reference_value(cause_id)),
                ("title".to_owned(), text_value(title)),
                (
                    "action_type".to_owned(),
                    PropertyValue::EnumValue(action_type.clone()),
                ),
                ("responsible".to_owned(), text_value(&responsible)),
                ("due".to_owned(), text_value(&due)),
                (
                    "status".to_owned(),
                    PropertyValue::EnumValue("open".to_owned()),
                ),
            ]),
            BTreeSet::new(),
            format!("action {title} on {cause_id}"),
        )?;
        Ok(format!(
            "created {ACTION_TYPE} {id}: {title} on {cause_id} ({action_type}, {responsible}, due {due})"
        ))
    }

    pub(in crate::scenario) fn set_action_status_inner(
        &mut self,
        action_id: &str,
        status: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        if !ACTION_STATUSES.contains(&status) {
            return Err(format!(
                "action status {status} is not allowed; allowed: {}",
                ACTION_STATUSES.join(", ")
            ));
        }
        let action = self.fetch_quality(ACTION_TYPE, action_id)?;
        let old = action.text("status").unwrap_or_default();
        if old == status {
            return Err(format!("{action_id} is already {status}"));
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "status".to_owned(),
            PropertyChange::Set(PropertyValue::EnumValue(status.to_owned())),
        );
        self.update_quality_object(
            &ObjectId::new(action_id),
            changes,
            "quality.action.status",
            format!("status={old}"),
            format!("status={status}"),
        )?;
        Ok(format!("{action_id}: {old} -> {status}"))
    }

    /// A detection control must be a Control Plan control of the same assignment as the
    /// failure mode it detects.
    fn check_detection_control(&self, control_id: &str, failure_mode: &Row) -> Result<(), String> {
        let control = self.fetch_quality(CONTROL_TYPE, control_id)?;
        let controlled = control.text("assignment").unwrap_or_default();
        let analysed = failure_mode.text("assignment").unwrap_or_default();
        if controlled != analysed {
            return Err(format!(
                "{control_id} controls {controlled}, but failure mode {} is on {analysed}",
                failure_mode.id
            ));
        }
        Ok(())
    }

    /// The rating an Object had when it was first recorded, from the history library.
    pub(super) fn first_rating(&self, id: &str, name: &str) -> Option<u8> {
        self.history
            .entries_of(&ObjectId::new(id))
            .first()
            .and_then(|entry| match entry.record.properties.get(name) {
                Some(PropertyValue::Number(number)) => Some(*number as u8),
                _ => None,
            })
    }

    /// The PFMEA of every active assignment, or of one subject's assignments, followed by
    /// the risk counts and the findings.
    pub fn show_fmea(&mut self, subject_id: Option<&str>) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let mut active = Predicate::Not(Box::new(Predicate::Exists {
            field: "ended_at".to_owned(),
        }));
        if let Some(id) = subject_id {
            self.fetch_quality(SUBJECT_TYPE, id)?;
            active = Predicate::And(vec![active, equals("subject", reference_value(id))]);
        }
        let assignments = rows(&self.query_quality(ASSIGNMENT_TYPE, None, Some(active))?);
        let by_id = |rows: Vec<Row>| {
            rows.into_iter()
                .map(|row| (row.id.clone(), row))
                .collect::<BTreeMap<_, _>>()
        };
        let characteristics = by_id(rows(&self.query_quality(
            CHARACTERISTIC_TYPE,
            None,
            None,
        )?));
        let subjects = by_id(rows(&self.query_quality(SUBJECT_TYPE, None, None)?));
        let controls = by_id(rows(&self.query_quality(CONTROL_TYPE, None, None)?));
        let group = |rows: Vec<Row>, field: &str| {
            let mut grouped = BTreeMap::<String, Vec<Row>>::new();
            for row in rows {
                if let Some(owner) = row.text(field) {
                    grouped.entry(owner).or_default().push(row);
                }
            }
            grouped
        };
        let modes = group(
            rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?),
            "assignment",
        );
        let causes = group(
            rows(&self.query_quality(FAILURE_CAUSE_TYPE, None, None)?),
            "failure_mode",
        );
        let actions = group(rows(&self.query_quality(ACTION_TYPE, None, None)?), "cause");

        let mut output =
            format!("Process FMEA (RPN = S x O x D; Action Priority: {ACTION_PRIORITY_SOURCE})\n");
        if assignments.is_empty() {
            output.push_str("  no active assignments\n");
            return Ok(output);
        }
        let name = |rows: &BTreeMap<String, Row>, id: &str| {
            rows.get(id)
                .and_then(|row| row.text("name"))
                .unwrap_or_else(|| "?".to_owned())
        };
        let mut by_subject = BTreeMap::<(String, String), Vec<&Row>>::new();
        for assignment in &assignments {
            let subject = assignment.text("subject").unwrap_or_default();
            by_subject
                .entry((name(&subjects, &subject), subject))
                .or_default()
                .push(assignment);
        }

        let mut priorities = BTreeMap::from([('H', 0), ('M', 0), ('L', 0)]);
        let mut statuses = BTreeMap::<String, usize>::new();
        let mut high_without_action = Vec::new();
        let mut detection_without_control = Vec::new();
        let mut closed_with_open_actions = Vec::new();
        let mut not_analysed = Vec::new();
        for ((subject_name, subject), assignments) in &by_subject {
            let _ = writeln!(output, "  {subject_name} ({subject})");
            for assignment in assignments {
                let characteristic_id = assignment.text("characteristic").unwrap_or_default();
                let characteristic_name = name(&characteristics, &characteristic_id);
                let significance = characteristics
                    .get(&characteristic_id)
                    .and_then(|row| row.text("significance"))
                    .filter(|significance| significance != "none");
                let _ = write!(output, "    {} {characteristic_name}", assignment.id);
                if let Some(significance) = &significance {
                    let _ = write!(output, " [{significance}]");
                }
                output.push('\n');
                let Some(modes) = modes.get(&assignment.id) else {
                    output.push_str("      not analysed\n");
                    if let Some(significance) = significance
                        .as_deref()
                        .filter(|significance| NEEDS_ANALYSIS.contains(significance))
                    {
                        not_analysed.push(format!(
                            "{} {characteristic_name} [{significance}] @ {subject_name}",
                            assignment.id
                        ));
                    }
                    continue;
                };
                for mode in modes {
                    let severity = rating_of(mode, "severity");
                    let _ = writeln!(
                        output,
                        "      FM {} {} -> {} effect: {} (S{severity})",
                        mode.id,
                        mode.text("mode").unwrap_or_default(),
                        mode.text("effect_level").unwrap_or_default(),
                        mode.text("effect").unwrap_or_default()
                    );
                    let Some(mode_causes) = causes.get(&mode.id) else {
                        output.push_str("        no cause analysed\n");
                        continue;
                    };
                    for cause in mode_causes {
                        let occurrence = rating_of(cause, "occurrence");
                        let detection = rating_of(cause, "detection");
                        let status = cause.text("status").unwrap_or_default();
                        let priority = action_priority(severity, occurrence, detection);
                        if let Some(priority) = priority {
                            *priorities.entry(priority).or_default() += 1;
                        }
                        *statuses.entry(status.clone()).or_default() += 1;
                        let initial = match (
                            self.first_rating(&mode.id, "severity"),
                            self.first_rating(&cause.id, "occurrence"),
                            self.first_rating(&cause.id, "detection"),
                        ) {
                            (Some(s), Some(o), Some(d))
                                if rpn(s, o, d) != rpn(severity, occurrence, detection) =>
                            {
                                format!(", initial RPN {}", rpn(s, o, d))
                            }
                            _ => String::new(),
                        };
                        let _ = writeln!(
                            output,
                            "        FC {} {} [{}]: {}{initial}, {status}",
                            cause.id,
                            cause.text("cause").unwrap_or_default(),
                            cause.text("cause_type").unwrap_or_default(),
                            risk_text(severity, occurrence, detection)
                        );
                        if let Some(prevention) = cause.text("prevention") {
                            let _ = writeln!(output, "          prevention: {prevention}");
                        }
                        match cause
                            .text("detection_control")
                            .and_then(|id| controls.get(&id).map(|control| (id, control)))
                        {
                            Some((id, control)) => {
                                let _ = writeln!(
                                    output,
                                    "          detection: {id} {} ({}, sample {}, {})",
                                    control.text("method").unwrap_or_default(),
                                    control.text("technique").unwrap_or_default(),
                                    control.text("sample_size").unwrap_or_default(),
                                    control.text("frequency").unwrap_or_default()
                                );
                            }
                            None => {
                                output.push_str("          detection: no Control Plan control\n");
                                if detection < 10 {
                                    detection_without_control.push(format!(
                                        "{} D{detection} {}",
                                        cause.id,
                                        cause_label(cause)
                                    ));
                                }
                            }
                        }
                        let cause_actions =
                            actions.get(&cause.id).map(Vec::as_slice).unwrap_or(&[]);
                        for action in cause_actions {
                            let _ = writeln!(
                                output,
                                "          action {} {} [{}] {}, due {}: {}",
                                action.id,
                                action.text("title").unwrap_or_default(),
                                action.text("action_type").unwrap_or_default(),
                                action.text("responsible").unwrap_or_default(),
                                action.text("due").unwrap_or_default(),
                                action.text("status").unwrap_or_default()
                            );
                        }
                        let live = cause_actions.iter().any(|action| {
                            action
                                .text("status")
                                .is_some_and(|status| LIVE_ACTION.contains(&status.as_str()))
                        });
                        if priority == Some('H') && !live && status != "closed" {
                            high_without_action.push(format!(
                                "{} {} (S{severity} O{occurrence} D{detection})",
                                cause.id,
                                cause_label(cause)
                            ));
                        }
                        let open = cause_actions.iter().any(|action| {
                            matches!(
                                action.text("status").as_deref(),
                                Some("open" | "in_progress")
                            )
                        });
                        if status == "closed" && open {
                            closed_with_open_actions.push(format!(
                                "{} {}",
                                cause.id,
                                cause_label(cause)
                            ));
                        }
                    }
                }
            }
        }

        let _ = writeln!(
            output,
            "  Action Priority: H {}, M {}, L {}",
            priorities[&'H'], priorities[&'M'], priorities[&'L']
        );
        if !statuses.is_empty() {
            let _ = writeln!(
                output,
                "  Lines: {}",
                statuses
                    .iter()
                    .map(|(status, count)| format!("{status} {count}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        for (title, list) in [
            ("AP H without an action", high_without_action),
            (
                "detection rated better than 10 without a Control Plan control",
                detection_without_control,
            ),
            (
                "lines closed while actions are still open",
                closed_with_open_actions,
            ),
            (
                "legal, safety, special or critical characteristics not analysed",
                not_analysed,
            ),
        ] {
            if list.is_empty() {
                continue;
            }
            let _ = writeln!(output, "  FINDING: {} {title}:", list.len());
            for entry in list {
                let _ = writeln!(output, "    {entry}");
            }
        }
        Ok(output)
    }
}

fn rating_option(options: &BTreeMap<String, String>, name: &str) -> Result<u8, String> {
    parse_rating(
        name,
        options
            .get(name)
            .map(String::as_str)
            .ok_or_else(|| format!("--{name} is required"))?,
    )
}

fn rating_of(row: &Row, name: &str) -> u8 {
    row.number(name).unwrap_or(0.0) as u8
}

fn cause_label(cause: &Row) -> String {
    cause.text("cause").unwrap_or_default()
}

/// "S8 O4 D3, RPN 96 (Medium), AP H".
fn risk_text(severity: u8, occurrence: u8, detection: u8) -> String {
    let rpn = rpn(severity, occurrence, detection);
    format!(
        "S{severity} O{occurrence} D{detection}, RPN {rpn} ({}), AP {}",
        rpn_level(rpn),
        action_priority(severity, occurrence, detection)
            .map(String::from)
            .unwrap_or_else(|| "?".to_owned())
    )
}

/// A calendar date written as YYYY-MM-DD (month 1-12, day 1-31).
pub(super) fn is_calendar_date(text: &str) -> bool {
    let parts = text.split('-').collect::<Vec<_>>();
    match parts.as_slice() {
        [year, month, day] => {
            year.len() == 4
                && month.len() == 2
                && day.len() == 2
                && year.parse::<u16>().is_ok()
                && month
                    .parse::<u8>()
                    .is_ok_and(|month| (1..=12).contains(&month))
                && day.parse::<u8>().is_ok_and(|day| (1..=31).contains(&day))
        }
        _ => false,
    }
}
