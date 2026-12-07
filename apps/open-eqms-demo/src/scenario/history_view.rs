//! History for the demo application: a snapshot of every Object is recorded after each
//! state-changing command, and past states can be recalled, compared and evaluated.
//!
//! The wrappers below give every state-changing command the same ending: record what
//! changed. The commands themselves (`*_inner`) are unchanged.

use super::*;
use crate::history::{ChangeKind, ObjectChange};
use crate::presentation::{render_object, render_property_value};

impl DemoApp {
    pub fn register_asset(&mut self, input: RegisterAssetInput) -> OperationOutcome {
        let outcome = self.register_asset_inner(input);
        self.record_history("register-asset");
        outcome
    }

    pub fn record_calibration(&mut self, input: RecordCalibrationInput) -> OperationOutcome {
        let outcome = self.record_calibration_inner(input);
        self.record_history("record-calibration");
        outcome
    }

    pub fn transition_asset(
        &mut self,
        asset_id: &ObjectId,
        to_node: &str,
    ) -> Result<TransitionOutcome, String> {
        let outcome = self.transition_asset_inner(asset_id, to_node);
        self.record_history("transition-asset");
        outcome
    }

    pub fn define_level(&mut self, name: &str, rank: &str) -> Result<String, String> {
        let outcome = self.define_level_inner(name, rank);
        self.record_history("define-level");
        outcome
    }

    pub fn add_subject(
        &mut self,
        name: &str,
        level_name: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.add_subject_inner(name, level_name, args);
        self.record_history("add-subject");
        outcome
    }

    pub fn define_characteristic(&mut self, name: &str, args: &[String]) -> Result<String, String> {
        let outcome = self.define_characteristic_inner(name, args);
        self.record_history("define-characteristic");
        outcome
    }

    pub fn assign_characteristic(
        &mut self,
        characteristic_id: &str,
        subject_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.assign_characteristic_inner(characteristic_id, subject_id, args);
        self.record_history("assign-characteristic");
        outcome
    }

    pub fn record_value(
        &mut self,
        assignment_id: &str,
        value: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.record_value_inner(assignment_id, value, args);
        self.record_history("record-value");
        outcome
    }

    pub fn add_dependency(
        &mut self,
        cause_id: &str,
        effect_id: &str,
        kind: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.add_dependency_inner(cause_id, effect_id, kind, args);
        self.record_history("add-dependency");
        outcome
    }

    pub fn add_control(&mut self, assignment_id: &str, args: &[String]) -> Result<String, String> {
        let outcome = self.add_control_inner(assignment_id, args);
        self.record_history("add-control");
        outcome
    }

    pub fn set_control_gauge(&mut self, control_id: &str, gauge: &str) -> Result<String, String> {
        let outcome = self.set_control_gauge_inner(control_id, gauge);
        self.record_history("set-control-gauge");
        outcome
    }

    pub fn add_failure_mode(
        &mut self,
        assignment_id: &str,
        mode: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.add_failure_mode_inner(assignment_id, mode, args);
        self.record_history("add-failure-mode");
        outcome
    }

    pub fn add_failure_cause(
        &mut self,
        failure_mode_id: &str,
        cause: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.add_failure_cause_inner(failure_mode_id, cause, args);
        self.record_history("add-failure-cause");
        outcome
    }

    pub fn rate_failure_cause(
        &mut self,
        cause_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.rate_failure_cause_inner(cause_id, args);
        self.record_history("rate-failure-cause");
        outcome
    }

    pub fn easy_item(
        &mut self,
        subject_name: &str,
        characteristic_name: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.easy_item_inner(subject_name, characteristic_name, args);
        self.record_history("easy-item");
        outcome
    }

    pub fn easy_risk(
        &mut self,
        assignment_id: &str,
        mode: &str,
        cause: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.easy_risk_inner(assignment_id, mode, cause, args);
        self.record_history("easy-risk");
        outcome
    }

    pub fn easy_detection(&mut self, cause_id: &str, args: &[String]) -> Result<String, String> {
        let outcome = self.easy_detection_inner(cause_id, args);
        self.record_history("easy-detection");
        outcome
    }

    pub fn set_prevention(
        &mut self,
        cause_id: &str,
        prevention: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.set_prevention_inner(cause_id, prevention, args);
        self.record_history("set-prevention");
        outcome
    }

    pub fn issue_instruction(&mut self, subject_id: &str) -> Result<String, String> {
        let outcome = self.issue_instruction_inner(subject_id);
        self.record_history("issue-instruction");
        outcome
    }

    pub fn record_training(
        &mut self,
        instruction_id: &str,
        person: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.record_training_inner(instruction_id, person, args);
        self.record_history("record-training");
        outcome
    }

    pub fn correct_text(&mut self, line_id: &str, args: &[String]) -> Result<String, String> {
        let outcome = self.correct_text_inner(line_id, args);
        self.record_history("correct-text");
        outcome
    }

    pub fn add_action(
        &mut self,
        cause_id: &str,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.add_action_inner(cause_id, title, args);
        self.record_history("add-action");
        outcome
    }

    pub fn set_action_status(&mut self, action_id: &str, status: &str) -> Result<String, String> {
        let outcome = self.set_action_status_inner(action_id, status);
        self.record_history("set-action-status");
        outcome
    }

    pub fn add_evidence(
        &mut self,
        target_id: &str,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.add_evidence_inner(target_id, title, args);
        self.record_history("add-evidence");
        outcome
    }

    pub fn add_production_order(&mut self, title: &str, args: &[String]) -> Result<String, String> {
        let outcome = self.add_production_order_inner(title, args);
        self.record_history("add-production-order");
        outcome
    }

    pub fn report_production(&mut self, order_id: &str, done: &str) -> Result<String, String> {
        let outcome = self.report_production_inner(order_id, done);
        self.record_history("report-production");
        outcome
    }

    pub fn set_order_status(&mut self, order_id: &str, status: &str) -> Result<String, String> {
        let outcome = self.set_order_status_inner(order_id, status);
        self.record_history("set-order-status");
        outcome
    }

    pub fn add_maintenance(&mut self, title: &str, args: &[String]) -> Result<String, String> {
        let outcome = self.add_maintenance_inner(title, args);
        self.record_history("add-maintenance");
        outcome
    }

    pub fn set_maintenance_status(&mut self, id: &str, status: &str) -> Result<String, String> {
        let outcome = self.set_maintenance_status_inner(id, status);
        self.record_history("set-maintenance-status");
        outcome
    }

    pub fn add_activity(&mut self, what: &str, args: &[String]) -> Result<String, String> {
        let outcome = self.add_activity_inner(what, args);
        self.record_history("add-activity");
        outcome
    }

    pub fn trace_claim(&mut self, claim_id: &str, args: &[String]) -> Result<String, String> {
        let outcome = self.trace_claim_inner(claim_id, args);
        self.record_history("trace-claim");
        outcome
    }

    pub fn add_claim(&mut self, title: &str, args: &[String]) -> Result<String, String> {
        let outcome = self.add_claim_inner(title, args);
        self.record_history("add-claim");
        outcome
    }

    pub fn add_claim_member(
        &mut self,
        claim_id: &str,
        name: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.add_claim_member_inner(claim_id, name, args);
        self.record_history("add-claim-member");
        outcome
    }

    pub fn set_claim_step(
        &mut self,
        claim_id: &str,
        step: &str,
        status: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.set_claim_step_inner(claim_id, step, status, args);
        self.record_history("set-claim-step");
        outcome
    }

    pub fn add_claim_cause(
        &mut self,
        claim_id: &str,
        failure: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.add_claim_cause_inner(claim_id, failure, args);
        self.record_history("add-claim-cause");
        outcome
    }

    pub fn close_claim(&mut self, claim_id: &str, lessons: &str) -> Result<String, String> {
        let outcome = self.close_claim_inner(claim_id, lessons);
        self.record_history("close-claim");
        outcome
    }

    pub fn set_kpi_target(
        &mut self,
        kpi: &str,
        target: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.set_kpi_target_inner(kpi, target, args);
        self.record_history("set-kpi-target");
        outcome
    }

    pub fn add_msa_study(&mut self, title: &str, args: &[String]) -> Result<String, String> {
        let outcome = self.add_msa_study_inner(title, args);
        self.record_history("add-msa-study");
        outcome
    }

    pub fn validate_action(
        &mut self,
        action_id: &str,
        evidence_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.validate_action_inner(action_id, evidence_id, args);
        self.record_history("validate-action");
        outcome
    }

    pub fn open_eight_d(
        &mut self,
        failure_mode_id: &str,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.open_eight_d_inner(failure_mode_id, title, args);
        self.record_history("open-8d");
        outcome
    }

    pub fn set_eight_d_step(
        &mut self,
        eight_d_id: &str,
        step: &str,
        text: &str,
    ) -> Result<String, String> {
        let outcome = self.set_eight_d_step_inner(eight_d_id, step, text);
        self.record_history("set-8d-step");
        outcome
    }

    pub fn add_eight_d_analysis(
        &mut self,
        eight_d_id: &str,
        kind: &str,
        text: &str,
    ) -> Result<String, String> {
        let outcome = self.add_eight_d_analysis_inner(eight_d_id, kind, text);
        self.record_history("add-8d-analysis");
        outcome
    }

    pub fn set_eight_d_root_cause(
        &mut self,
        eight_d_id: &str,
        cause_id: &str,
    ) -> Result<String, String> {
        let outcome = self.set_eight_d_root_cause_inner(eight_d_id, cause_id);
        self.record_history("set-8d-root-cause");
        outcome
    }

    pub fn close_eight_d(&mut self, eight_d_id: &str) -> Result<String, String> {
        let outcome = self.close_eight_d_inner(eight_d_id);
        self.record_history("close-8d");
        outcome
    }

    pub fn show_fmea_at(
        &mut self,
        subject_id: Option<&str>,
        at: Option<&str>,
    ) -> Result<String, String> {
        let note = self.view_note(at)?;
        let body = self.with_view(at, |app| app.show_fmea(subject_id))?;
        Ok(format!("{note}{body}"))
    }

    pub fn show_control_plan_at(
        &mut self,
        subject_id: Option<&str>,
        at: Option<&str>,
    ) -> Result<String, String> {
        let note = self.view_note(at)?;
        let body = self.with_view(at, |app| app.show_control_plan(subject_id))?;
        Ok(format!("{note}{body}"))
    }

    pub fn end_assignment(
        &mut self,
        assignment_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        let outcome = self.end_assignment_inner(assignment_id, args);
        self.record_history("end-assignment");
        outcome
    }

    pub(super) fn track_transaction(&mut self, id: String) {
        self.last_transaction = Some(id.clone());
        self.appended_transactions.insert(id);
    }

    pub(super) fn temporal_scope(&self) -> TemporalScope {
        match self.view_position {
            Some(position) => TemporalScope::PointInTime {
                at: position.to_string(),
            },
            None => TemporalScope::Current,
        }
    }

    /// Makes a source read the past state the app is currently looking at, if any.
    pub(super) fn in_view(&self, provider: ObjectRuntimeQuerySource) -> ObjectRuntimeQuerySource {
        match self.view_position {
            Some(position) => provider.as_of_snapshot(self.history.state_at(position)),
            None => provider,
        }
    }

    /// Records a snapshot of every Object whose version is newer than its last snapshot.
    /// The Objects are read through Object Runtime's public bulk-read operation.
    fn record_history(&mut self, cause: &str) {
        let mut changed = Vec::new();
        let _ = self.object_runtime.visit_all_objects(|record| {
            if self.history.latest_version(&record.id) != Some(record.version) {
                changed.push(record.clone());
            }
            Ok(())
        });
        for record in changed {
            // The newest Transaction belongs to the first snapshot it caused only.
            let transaction = self
                .last_transaction
                .clone()
                .filter(|id| self.last_recorded_transaction.as_ref() != Some(id));
            if self
                .history
                .record(cause, transaction.clone(), record)
                .is_ok()
                && transaction.is_some()
            {
                self.last_recorded_transaction = transaction;
            }
        }
    }

    /// A point in time is a history position (`7`) or a recorded Transaction (`txn-0004`),
    /// meaning the state right after that entry.
    pub(super) fn resolve_point(&self, token: &str) -> Result<u64, String> {
        let last = self.history.last_position();
        if let Ok(position) = token.parse::<u64>() {
            return if position <= last {
                Ok(position)
            } else {
                Err(format!(
                    "position {position} is beyond the recorded history (last position {last})"
                ))
            };
        }
        self.history.position_of_transaction(token).ok_or_else(|| {
            format!("{token} is neither a history position nor a recorded transaction")
        })
    }

    pub(super) fn with_view<T>(
        &mut self,
        at: Option<&str>,
        run: impl FnOnce(&mut Self) -> Result<T, String>,
    ) -> Result<T, String> {
        let position = match at {
            Some(token) => Some(self.resolve_point(token)?),
            None => None,
        };
        let previous = std::mem::replace(&mut self.view_position, position);
        let result = run(self);
        self.view_position = previous;
        result
    }

    pub(super) fn view_note(&self, at: Option<&str>) -> Result<String, String> {
        match at {
            Some(token) => Ok(format!(
                "State as of {token} (history position {})\n",
                self.resolve_point(token)?
            )),
            None => Ok(String::new()),
        }
    }

    pub fn show_history(&self, object_id: Option<&str>) -> Result<String, String> {
        let mut output = String::from("History\n");
        let mut shown = 0;
        for entry in self.history.entries() {
            if object_id.is_some_and(|id| entry.record.id.as_str() != id) {
                continue;
            }
            shown += 1;
            let _ = writeln!(
                output,
                "  {:>4}  {}  {}@{} v{}  {}  {}",
                entry.position,
                entry.record.id,
                entry.record.object_type.name,
                entry.record.object_type.version,
                entry.record.version.value(),
                entry.cause,
                entry.transaction.as_deref().unwrap_or("-"),
            );
        }
        if shown == 0 {
            output.push_str("  no entries\n");
        }
        Ok(output)
    }

    pub fn show_state(&self, object_id: &str, point: &str) -> Result<String, String> {
        let position = self.resolve_point(point)?;
        let record = self
            .history
            .object_at(&ObjectId::new(object_id), position)
            .ok_or_else(|| format!("{object_id} did not exist at history position {position}"))?;
        Ok(render_object(
            &format!("State of {object_id} at history position {position}"),
            record,
        ))
    }

    pub fn compare_points(&self, from: &str, to: &str) -> Result<String, String> {
        let from_position = self.resolve_point(from)?;
        let to_position = self.resolve_point(to)?;
        let changes = self.history.changes_between(from_position, to_position)?;
        let mut output = format!("Changes from position {from_position} to {to_position}\n");
        if changes.is_empty() {
            output.push_str("  no changes\n");
        }
        for change in &changes {
            render_change(change, &mut output);
        }
        Ok(output)
    }

    /// How the value of one assignment developed: every recorded change of its value,
    /// its basis, and the end of its validity.
    pub fn show_value_history(&self, assignment_id: &str) -> Result<String, String> {
        let id = ObjectId::new(assignment_id);
        let entries = self.history.entries_of(&id);
        let is_assignment = entries.first().is_some_and(|entry| {
            entry.record.object_type.name == crate::quality_model::ASSIGNMENT_TYPE
        });
        if !is_assignment {
            return Err(format!("{assignment_id} is not a quality.assignment"));
        }
        let last = self.history.last_position();
        let text = |record: &ObjectRecord, name: &str| record.properties.get(name).map(plain);
        let name_of = |reference: Option<String>| {
            reference
                .and_then(|id| self.history.object_at(&ObjectId::new(id), last))
                .and_then(|record| text(record, "name"))
                .unwrap_or_default()
        };
        let current = &entries[entries.len() - 1].record;
        let mut output = format!(
            "Value history of {assignment_id} [{} @ {}]\n",
            name_of(text(current, "characteristic")),
            name_of(text(current, "subject"))
        );

        let tracked = [
            "value",
            "value_basis",
            "value_reference",
            "assessor",
            "rationale",
            "ended_at",
        ];
        let mut previous: Option<&ObjectRecord> = None;
        let mut lines = 0;
        for entry in &entries {
            let record = &entry.record;
            let changed = tracked.iter().any(|name| {
                previous.map(|p| p.properties.get(*name)) != Some(record.properties.get(*name))
            });
            if changed
                && tracked
                    .iter()
                    .any(|name| record.properties.contains_key(*name))
            {
                lines += 1;
                let _ = write!(
                    output,
                    "  position {:>3}  {}",
                    entry.position,
                    entry.transaction.as_deref().unwrap_or("-")
                );
                match text(record, "value") {
                    Some(value) => {
                        let _ = write!(
                            output,
                            "  value {value} ({}: {})",
                            text(record, "value_basis").unwrap_or_default(),
                            text(record, "value_reference").unwrap_or_default()
                        );
                        if let Some(assessor) = text(record, "assessor") {
                            let _ = write!(
                                output,
                                " [subjective, assessor {assessor}, rationale: {}]",
                                text(record, "rationale").unwrap_or_default()
                            );
                        }
                    }
                    None => output.push_str("  no value"),
                }
                if let Some(ended) = text(record, "ended_at") {
                    let _ = write!(output, "  ENDED {ended}");
                }
                output.push('\n');
            }
            previous = Some(record);
        }
        if lines == 0 {
            output.push_str("  no value recorded yet\n");
        }
        Ok(output)
    }

    /// Every snapshot as tab-separated rows, one row per property or relation, so the
    /// history can be saved and analysed outside the program.
    pub fn export_history(&self) -> Result<String, String> {
        let field = |value: &str| crate::journal::encode_command(&[value.to_owned()]);
        let mut output = String::from(
            "position\tcause\ttransaction\tobject_id\tobject_type\tversion\tlifecycle_state\tkind\tname\tvalue\n",
        );
        for entry in self.history.entries() {
            let record = &entry.record;
            let prefix = format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                entry.position,
                field(&entry.cause),
                field(entry.transaction.as_deref().unwrap_or("")),
                field(record.id.as_str()),
                field(&format!(
                    "{}@{}",
                    record.object_type.name, record.object_type.version
                )),
                record.version.value(),
                field(record.lifecycle_state.as_str()),
            );
            for (name, value) in &record.properties {
                let _ = writeln!(
                    output,
                    "{prefix}\tproperty\t{}\t{}",
                    field(name),
                    field(&plain(value))
                );
            }
            for relation in &record.relations {
                let _ = writeln!(
                    output,
                    "{prefix}\trelation\t{}\t{}",
                    field(&relation.relation_type),
                    field(relation.target_id.as_str())
                );
            }
        }
        // The command adds the final line break; none here keeps the last row last.
        Ok(output.trim_end_matches('\n').to_owned())
    }

    pub fn show_characteristics_at(
        &mut self,
        subject_id: Option<&str>,
        at: Option<&str>,
    ) -> Result<String, String> {
        let note = self.view_note(at)?;
        let body = self.with_view(at, |app| app.show_characteristics(subject_id))?;
        Ok(format!("{note}{body}"))
    }

    pub fn show_impact_at(
        &mut self,
        assignment_id: &str,
        direction: &str,
        depth: Option<&str>,
        at: Option<&str>,
    ) -> Result<String, String> {
        let note = self.view_note(at)?;
        let body = self.with_view(at, |app| app.show_impact(assignment_id, direction, depth))?;
        Ok(format!("{note}{body}"))
    }

    /// Deterministic counts of how well the recorded characteristics are evidenced, at one
    /// point in time or as a change between two. Counts only: no scores.
    pub fn show_evaluation(
        &mut self,
        at: Option<&str>,
        against: Option<&str>,
    ) -> Result<String, String> {
        let now = self.with_view(at, |app| app.evaluation_counters())?;
        let mut output = String::from("Evidence evaluation\n");
        let now_label = at
            .map(|token| format!("as of {token}"))
            .unwrap_or_else(|| "current".to_owned());
        match against {
            None => {
                let _ = writeln!(output, "  state: {now_label}");
                for (label, value) in &now {
                    let _ = writeln!(output, "  {label}: {value}");
                }
            }
            Some(earlier) => {
                let then = self.with_view(Some(earlier), |app| app.evaluation_counters())?;
                let _ = writeln!(output, "  from: as of {earlier}   to: {now_label}");
                for ((label, before), (_, after)) in then.iter().zip(&now) {
                    let delta = after - before;
                    let sign = if delta > 0 { "+" } else { "" };
                    let _ = writeln!(output, "  {label}: {before} -> {after} ({sign}{delta})");
                }
            }
        }
        Ok(output)
    }
}

fn render_change(change: &ObjectChange, output: &mut String) {
    match change.kind {
        ChangeKind::Created => {
            let _ = writeln!(
                output,
                "  created {} {} (v{})",
                change.id,
                change.object_type,
                change.version_after.value()
            );
        }
        ChangeKind::Changed => {
            let _ = writeln!(
                output,
                "  changed {} {} v{} -> v{}",
                change.id,
                change.object_type,
                change.version_before.map(|v| v.value()).unwrap_or_default(),
                change.version_after.value()
            );
        }
    }
    if let Some((before, after)) = &change.lifecycle {
        let _ = writeln!(output, "    lifecycle: {before} -> {after}");
    }
    for property in &change.properties {
        let show = |value: &Option<PropertyValue>| {
            value
                .as_ref()
                .map(plain)
                .unwrap_or_else(|| "(none)".to_owned())
        };
        let _ = writeln!(
            output,
            "    {}: {} -> {}",
            property.name,
            show(&property.before),
            show(&property.after)
        );
    }
    for relation in &change.relations_added {
        let _ = writeln!(output, "    + relation {relation}");
    }
    for relation in &change.relations_removed {
        let _ = writeln!(output, "    - relation {relation}");
    }
}

/// A value as people read it: text without its language tag.
fn plain(value: &PropertyValue) -> String {
    match value {
        PropertyValue::Text { value, .. } => value.clone(),
        other => render_property_value(other),
    }
}
