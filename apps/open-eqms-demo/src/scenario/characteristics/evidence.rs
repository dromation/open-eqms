//! Evidence for PFMEA actions and Control Plan controls, and the validation of an action's
//! effectiveness (demo content, `evidence_model`). Both are added, never changed: a new
//! validation supersedes the earlier one and the trajectory keeps both.

use super::fmea::is_calendar_date;
use super::*;
use crate::evidence_model::{
    EVIDENCE_KINDS, EVIDENCE_RESULTS, EVIDENCE_TYPE, VALIDATION_RESULTS, VALIDATION_TYPE,
};
use crate::fmea_model::ACTION_TYPE;
use crate::quality_model::CONTROL_TYPE;

fn required_date(options: &BTreeMap<String, String>) -> Result<String, String> {
    let date = options.get("date").cloned().ok_or("--date is required")?;
    if !is_calendar_date(&date) {
        return Err(format!("--date must be a date YYYY-MM-DD, got {date}"));
    }
    Ok(date)
}

impl DemoApp {
    /// Records a piece of evidence for an action or a control.
    pub(in crate::scenario) fn add_evidence_inner(
        &mut self,
        target_id: &str,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["kind", "result", "date", "reference"])?;
        let kind = required_choice(&options, "kind", &EVIDENCE_KINDS)?;
        let result = required_choice(&options, "result", &EVIDENCE_RESULTS)?;
        let date = required_date(&options)?;
        let property = if let Ok(action) = self.fetch_quality(ACTION_TYPE, target_id) {
            if action.text("status").as_deref() == Some("cancelled") {
                return Err(format!("{target_id} is cancelled; it takes no evidence"));
            }
            "action"
        } else if self.fetch_quality(CONTROL_TYPE, target_id).is_ok() {
            "control"
        } else {
            return Err(format!(
                "{target_id} is neither a PFMEA action nor a Control Plan control"
            ));
        };
        let mut properties = BTreeMap::from([
            (property.to_owned(), reference_value(target_id)),
            ("title".to_owned(), text_value(title)),
            ("kind".to_owned(), PropertyValue::EnumValue(kind.clone())),
            (
                "result".to_owned(),
                PropertyValue::EnumValue(result.clone()),
            ),
            ("date".to_owned(), text_value(&date)),
        ]);
        if let Some(reference) = options.get("reference") {
            properties.insert("reference".to_owned(), text_value(reference));
        }
        let id = self.create_quality_object(
            EVIDENCE_TYPE,
            properties,
            BTreeSet::new(),
            format!("evidence {title} for {target_id}"),
        )?;
        Ok(format!(
            "created {EVIDENCE_TYPE} {id}: {title} for {property} {target_id} ({kind}, {result}, {date})"
        ))
    }

    /// Records whether a completed action was effective, based on one piece of its evidence.
    pub(in crate::scenario) fn validate_action_inner(
        &mut self,
        action_id: &str,
        evidence_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["result", "date", "note"])?;
        let result = required_choice(&options, "result", &VALIDATION_RESULTS)?;
        let date = required_date(&options)?;
        let action = self.fetch_quality(ACTION_TYPE, action_id)?;
        let status = action.text("status").unwrap_or_default();
        if !matches!(status.as_str(), "completed" | "closed") {
            return Err(format!(
                "{action_id} is {status}; validate it when it is completed or closed"
            ));
        }
        let evidence = self.fetch_quality(EVIDENCE_TYPE, evidence_id)?;
        if evidence.text("action").as_deref() != Some(action_id) {
            return Err(format!("{evidence_id} is not evidence for {action_id}"));
        }
        let evidence_result = evidence.text("result").unwrap_or_default();
        if result == "effective" && evidence_result != "pass" {
            return Err(format!(
                "{evidence_id} result is {evidence_result}; an effective validation needs passing evidence"
            ));
        }
        let evidence_date = evidence.text("date").unwrap_or_default();
        // Both are YYYY-MM-DD, so text order is date order.
        if date < evidence_date {
            return Err(format!(
                "validation date {date} is before the evidence date {evidence_date}"
            ));
        }
        let mut properties = BTreeMap::from([
            ("action".to_owned(), reference_value(action_id)),
            ("evidence".to_owned(), reference_value(evidence_id)),
            (
                "result".to_owned(),
                PropertyValue::EnumValue(result.clone()),
            ),
            ("date".to_owned(), text_value(&date)),
        ]);
        if let Some(note) = options.get("note") {
            properties.insert("note".to_owned(), text_value(note));
        }
        let id = self.create_quality_object(
            VALIDATION_TYPE,
            properties,
            BTreeSet::new(),
            format!("validation of {action_id}: {result}"),
        )?;
        Ok(format!(
            "created {VALIDATION_TYPE} {id}: {action_id} {} on {date} (evidence {evidence_id})",
            result.replace('_', " ")
        ))
    }
}
