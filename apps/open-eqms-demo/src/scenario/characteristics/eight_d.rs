//! 8D problem solving for the characteristics model (demo content), following the owner's
//! Open FMEA HTML version (see `eight_d_model`).
//!
//! An 8D starts from a PFMEA failure mode that actually happened. D4 names the PFMEA
//! failure cause that turned out to be the root cause, which closes the loop: an 8D can
//! only be closed when every step is written, the root cause is named and analysed (at
//! least one 5-Why answer), and the PFMEA line of that cause was updated after the 8D was
//! opened and has a Control Plan detection control (D7, prevent recurrence). The history
//! library tells whether the PFMEA line changed after the 8D was opened.

use super::easy::CORRECTION;
use super::*;
use crate::eight_d_model::{
    step_property, ANALYSIS_ENTRY_TYPE, ANALYSIS_KINDS, EIGHT_D_TYPE, GEMBA_RESULTS, STEPS,
    STEP_TITLES,
};
use crate::fmea_model::{FAILURE_CAUSE_TYPE, FAILURE_MODE_TYPE};

impl DemoApp {
    pub(in crate::scenario) fn open_eight_d_inner(
        &mut self,
        failure_mode_id: &str,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["owner", "team"])?;
        let owner = options.get("owner").cloned().ok_or("--owner is required")?;
        let team = options.get("team").cloned().ok_or("--team is required")?;
        self.fetch_quality(FAILURE_MODE_TYPE, failure_mode_id)?;
        let open = rows(&self.query_quality(
            EIGHT_D_TYPE,
            None,
            Some(Predicate::And(vec![
                equals("failure_mode", reference_value(failure_mode_id)),
                Predicate::Not(Box::new(equals(
                    "status",
                    PropertyValue::EnumValue("closed".to_owned()),
                ))),
            ])),
        )?);
        if let Some(existing) = open.first() {
            return Err(format!(
                "{failure_mode_id} already has an 8D that is not closed ({})",
                existing.id
            ));
        }
        let id = self.create_quality_object(
            EIGHT_D_TYPE,
            BTreeMap::from([
                ("failure_mode".to_owned(), reference_value(failure_mode_id)),
                ("title".to_owned(), text_value(title)),
                ("owner".to_owned(), text_value(&owner)),
                ("team".to_owned(), text_value(&team)),
                (
                    "status".to_owned(),
                    PropertyValue::EnumValue("open".to_owned()),
                ),
            ]),
            BTreeSet::new(),
            format!("8D {title} on {failure_mode_id}"),
        )?;
        Ok(format!(
            "created {EIGHT_D_TYPE} {id}: {title} on {failure_mode_id} (owner {owner})"
        ))
    }

    pub(in crate::scenario) fn set_eight_d_step_inner(
        &mut self,
        eight_d_id: &str,
        step: &str,
        text: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let step = step.to_ascii_uppercase();
        if !STEPS.contains(&step.as_str()) {
            return Err(format!(
                "step {step} is not allowed; allowed: {}",
                STEPS.join(", ")
            ));
        }
        let report = self.open_report(eight_d_id)?;
        let property = step_property(&step);
        let mut changes = ObjectChanges::default();
        changes
            .property_changes
            .insert(property.clone(), PropertyChange::Set(text_value(text)));
        start_work(&report, &mut changes);
        let before = if report.text(&property).is_some() {
            "written"
        } else {
            "empty"
        };
        self.update_quality_object(
            &ObjectId::new(eight_d_id),
            changes,
            "quality.eight_d.step",
            format!("{property}={before}"),
            format!("{property}=written"),
        )?;
        Ok(format!("{eight_d_id} {step} written"))
    }

    pub(in crate::scenario) fn add_eight_d_analysis_inner(
        &mut self,
        eight_d_id: &str,
        kind: &str,
        text: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        if !ANALYSIS_KINDS.contains(&kind) {
            return Err(format!(
                "analysis kind {kind} is not allowed; allowed: {}",
                ANALYSIS_KINDS.join(", ")
            ));
        }
        let gemba = choose(&options(args, &["gemba"])?, "gemba", &GEMBA_RESULTS, None)?;
        if gemba.is_some() && kind != "why" {
            return Err("a Gemba check belongs to a why, not to a 6M entry".to_owned());
        }
        self.open_report(eight_d_id)?;
        let order = rows(&self.query_quality(
            ANALYSIS_ENTRY_TYPE,
            None,
            Some(Predicate::And(vec![
                equals("eight_d", reference_value(eight_d_id)),
                equals("kind", PropertyValue::EnumValue(kind.to_owned())),
            ])),
        )?)
        .len()
            + 1;
        let mut values = BTreeMap::from([
            ("eight_d".to_owned(), reference_value(eight_d_id)),
            ("kind".to_owned(), PropertyValue::EnumValue(kind.to_owned())),
            ("order".to_owned(), PropertyValue::Number(order as f64)),
            ("text".to_owned(), text_value(text)),
        ]);
        if let Some(result) = &gemba {
            values.insert("gemba".to_owned(), PropertyValue::EnumValue(result.clone()));
        }
        let id = self.create_quality_object(
            ANALYSIS_ENTRY_TYPE,
            values,
            BTreeSet::new(),
            format!("{kind} {order} for {eight_d_id}"),
        )?;
        let checked = gemba
            .map(|result| format!(", Gemba check {}", result.to_uppercase()))
            .unwrap_or_default();
        Ok(format!(
            "created {ANALYSIS_ENTRY_TYPE} {id}: {kind} {order} for {eight_d_id}{checked}"
        ))
    }

    pub(in crate::scenario) fn set_eight_d_root_cause_inner(
        &mut self,
        eight_d_id: &str,
        cause_id: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let report = self.open_report(eight_d_id)?;
        let cause = self.fetch_quality(FAILURE_CAUSE_TYPE, cause_id)?;
        let mode = report.text("failure_mode").unwrap_or_default();
        if cause.text("failure_mode").as_deref() != Some(mode.as_str()) {
            return Err(format!(
                "{cause_id} is a cause of {}, but {eight_d_id} is about {mode}",
                cause.text("failure_mode").unwrap_or_default()
            ));
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "root_cause".to_owned(),
            PropertyChange::Set(reference_value(cause_id)),
        );
        start_work(&report, &mut changes);
        self.update_quality_object(
            &ObjectId::new(eight_d_id),
            changes,
            "quality.eight_d.root_cause",
            format!(
                "root_cause={}",
                report
                    .text("root_cause")
                    .unwrap_or_else(|| "none".to_owned())
            ),
            format!("root_cause={cause_id}"),
        )?;
        Ok(format!(
            "{eight_d_id} root cause: {cause_id} {}",
            cause.text("cause").unwrap_or_default()
        ))
    }

    pub(in crate::scenario) fn close_eight_d_inner(
        &mut self,
        eight_d_id: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let report = self.open_report(eight_d_id)?;
        let gaps = self.closure_gaps(&report)?;
        if !gaps.is_empty() {
            return Err(format!(
                "{eight_d_id} cannot be closed yet:\n  {}",
                gaps.join("\n  ")
            ));
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "status".to_owned(),
            PropertyChange::Set(PropertyValue::EnumValue("closed".to_owned())),
        );
        self.update_quality_object(
            &ObjectId::new(eight_d_id),
            changes,
            "quality.eight_d.closed",
            format!("status={}", report.text("status").unwrap_or_default()),
            "status=closed".to_owned(),
        )?;
        Ok(format!("{eight_d_id} closed"))
    }

    /// Every 8D in id order, or one 8D in full.
    pub fn show_eight_d(&mut self, eight_d_id: Option<&str>) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let Some(id) = eight_d_id else {
            let reports = rows(&self.query_quality(EIGHT_D_TYPE, None, None)?);
            let mut output = String::from("8D reports\n");
            if reports.is_empty() {
                output.push_str("  none\n");
            }
            for report in &reports {
                let gaps = self.closure_gaps(report)?.len();
                let _ = writeln!(
                    output,
                    "  {} {} [{}] on {}, owner {}{}",
                    report.id,
                    report.text("title").unwrap_or_default(),
                    report.text("status").unwrap_or_default(),
                    report.text("failure_mode").unwrap_or_default(),
                    report.text("owner").unwrap_or_default(),
                    if report.text("status").as_deref() == Some("closed") {
                        String::new()
                    } else {
                        format!(", {gaps} item(s) before closing")
                    }
                );
            }
            return Ok(output);
        };

        let report = self.fetch_quality(EIGHT_D_TYPE, id)?;
        let mode = self.fetch_quality(
            FAILURE_MODE_TYPE,
            &report.text("failure_mode").unwrap_or_default(),
        )?;
        let mut output = format!(
            "8D {id} {} [{}]\n  owner: {}; team: {}\n  failure mode: {} {} (S{})\n",
            report.text("title").unwrap_or_default(),
            report.text("status").unwrap_or_default(),
            report.text("owner").unwrap_or_default(),
            report.text("team").unwrap_or_default(),
            mode.id,
            mode.text("mode").unwrap_or_default(),
            mode.text("severity").unwrap_or_default()
        );
        for (step, title) in STEPS.iter().zip(STEP_TITLES) {
            match report.text(&step_property(step)) {
                Some(text) => {
                    let _ = writeln!(output, "  {step} {text}");
                }
                None => {
                    let _ = writeln!(output, "  {step} ({title}) -");
                }
            }
        }
        let mut entries = rows(&self.query_quality(
            ANALYSIS_ENTRY_TYPE,
            None,
            Some(equals("eight_d", reference_value(id))),
        )?);
        entries.sort_by(|left, right| {
            let key = |row: &Row| {
                (
                    ANALYSIS_KINDS
                        .iter()
                        .position(|kind| Some(*kind) == row.text("kind").as_deref()),
                    row.number("order").unwrap_or(0.0) as u64,
                )
            };
            key(left).cmp(&key(right))
        });
        if !entries.is_empty() {
            output.push_str("  Root cause analysis\n");
        }
        for entry in &entries {
            let kind = entry.text("kind").unwrap_or_default();
            let label = if kind == "why" {
                format!("why {}", entry.text("order").unwrap_or_default())
            } else {
                kind
            };
            let _ = writeln!(
                output,
                "    {label}: {}",
                entry.text("text").unwrap_or_default()
            );
        }
        match report.text("root_cause") {
            Some(cause_id) => {
                let cause = self.fetch_quality(FAILURE_CAUSE_TYPE, &cause_id)?;
                let _ = writeln!(
                    output,
                    "  root cause: {cause_id} {} (O{} D{}, {})",
                    cause.text("cause").unwrap_or_default(),
                    cause.text("occurrence").unwrap_or_default(),
                    cause.text("detection").unwrap_or_default(),
                    cause.text("status").unwrap_or_default()
                );
            }
            None => output.push_str("  root cause: not named\n"),
        }
        if report.text("status").as_deref() != Some("closed") {
            let gaps = self.closure_gaps(&report)?;
            if gaps.is_empty() {
                output.push_str("  ready to close\n");
            } else {
                let _ = writeln!(output, "  before closing ({}):", gaps.len());
                for gap in gaps {
                    let _ = writeln!(output, "    {gap}");
                }
            }
        }
        Ok(output)
    }

    fn open_report(&self, eight_d_id: &str) -> Result<Row, String> {
        let report = self.fetch_quality(EIGHT_D_TYPE, eight_d_id)?;
        if report.text("status").as_deref() == Some("closed") {
            return Err(format!("{eight_d_id} is closed"));
        }
        Ok(report)
    }

    /// What still stands between an 8D and its closure, in a fixed order.
    pub(super) fn closure_gaps(&self, report: &Row) -> Result<Vec<String>, String> {
        let mut gaps = STEPS
            .iter()
            .zip(STEP_TITLES)
            .filter(|(step, _)| report.text(&step_property(step)).is_none())
            .map(|(step, title)| format!("{step} ({title}) is not written"))
            .collect::<Vec<_>>();
        let whys = rows(&self.query_quality(
            ANALYSIS_ENTRY_TYPE,
            None,
            Some(Predicate::And(vec![
                equals("eight_d", reference_value(&report.id)),
                equals("kind", PropertyValue::EnumValue("why".to_owned())),
            ])),
        )?);
        if whys.is_empty() {
            gaps.push("no 5-Why answer recorded".to_owned());
        }
        let Some(cause_id) = report.text("root_cause") else {
            gaps.push("no PFMEA failure cause named as root cause (D4)".to_owned());
            return Ok(gaps);
        };
        let opened = self.first_position(&report.id);
        let last_change = self.last_position(&cause_id);
        if !matches!((opened, last_change), (Some(opened), Some(changed)) if changed > opened) {
            gaps.push(format!(
                "PFMEA line {cause_id} was not updated after the 8D was opened (D7)"
            ));
        }
        let cause = self.fetch_quality(FAILURE_CAUSE_TYPE, &cause_id)?;
        if cause.text("detection_control").is_none() {
            gaps.push(format!(
                "PFMEA line {cause_id} has no Control Plan detection control (D7)"
            ));
        }
        Ok(gaps)
    }

    fn first_position(&self, id: &str) -> Option<u64> {
        self.history
            .entries_of(&ObjectId::new(id))
            .first()
            .map(|entry| entry.position)
    }

    /// The last change of substance: a correction of wording is not one.
    fn last_position(&self, id: &str) -> Option<u64> {
        self.history
            .entries_of(&ObjectId::new(id))
            .into_iter()
            .filter(|entry| entry.cause != CORRECTION)
            .map(|entry| entry.position)
            .max()
    }
}

/// Writing into an open 8D starts the work on it.
fn start_work(report: &Row, changes: &mut ObjectChanges) {
    if report.text("status").as_deref() == Some("open") {
        changes.property_changes.insert(
            "status".to_owned(),
            PropertyChange::Set(PropertyValue::EnumValue("in_progress".to_owned())),
        );
    }
}
