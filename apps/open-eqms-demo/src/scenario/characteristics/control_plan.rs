//! Control Plan for the characteristics model (demo content).
//!
//! An assignment says what is required of a subject. A control says how that is kept
//! under control: the measurement or evaluation technique, the sample size and frequency,
//! the control method, and the reaction plan when the result is out of requirement (the
//! columns of an AIAG/IATF Control Plan). Controls are separate Objects that point at the
//! assignment they control, so one characteristic can have several (for example a
//! first-piece check and an SPC chart).
//!
//! `show-control-plan` is a derived view, read through the Query Engine. It also names
//! the gaps: legal, safety, special or critical characteristics that have no control.
//! These are deterministic findings, not scores.

use super::*;
use crate::asset_model::ASSET_OBJECT_TYPE_NAME;
use crate::quality_model::{CONTROL_METHODS, CONTROL_TYPE};

/// Significance classes that must not stay without a control.
pub(super) const NEEDS_CONTROL: [&str; 4] = ["legal", "safety", "special", "critical"];

impl DemoApp {
    pub(in crate::scenario) fn add_control_inner(
        &mut self,
        assignment_id: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(
            args,
            &[
                "technique",
                "sample",
                "frequency",
                "method",
                "reaction",
                "gauge",
            ],
        )?;
        let method = required_choice(&options, "method", &CONTROL_METHODS)?;
        let required = |name: &str| {
            options
                .get(name)
                .cloned()
                .ok_or_else(|| format!("--{name} is required"))
        };
        let technique = required("technique")?;
        let frequency = required("frequency")?;
        let reaction = required("reaction")?;
        let sample = required("sample")?;
        let sample_size = sample
            .parse::<u32>()
            .ok()
            .filter(|size| *size > 0)
            .ok_or_else(|| format!("--sample must be a whole number above zero, got {sample}"))?;

        if let Some(gauge) = options.get("gauge") {
            self.check_gauge(gauge)?;
        }
        let assignment = self.fetch_quality(ASSIGNMENT_TYPE, assignment_id)?;
        if let Some(ended) = assignment.text("ended_at") {
            return Err(format!(
                "{assignment_id} ended at {ended}; only an active assignment can be controlled"
            ));
        }
        let existing = rows(&self.query_quality(
            CONTROL_TYPE,
            None,
            Some(Predicate::And(vec![
                equals("assignment", reference_value(assignment_id)),
                equals("method", PropertyValue::EnumValue(method.clone())),
            ])),
        )?);
        if let Some(duplicate) = existing.first() {
            return Err(format!(
                "{assignment_id} is already controlled by {} with method {method}",
                duplicate.id
            ));
        }

        let mut properties = BTreeMap::from([
            ("assignment".to_owned(), reference_value(assignment_id)),
            ("technique".to_owned(), text_value(&technique)),
            (
                "sample_size".to_owned(),
                PropertyValue::Number(f64::from(sample_size)),
            ),
            ("frequency".to_owned(), text_value(&frequency)),
            (
                "method".to_owned(),
                PropertyValue::EnumValue(method.clone()),
            ),
            ("reaction".to_owned(), text_value(&reaction)),
        ]);
        if let Some(gauge) = options.get("gauge") {
            properties.insert("gauge".to_owned(), reference_value(gauge));
        }
        let id = self.create_quality_object(
            CONTROL_TYPE,
            properties,
            BTreeSet::new(),
            format!("control {method} for {assignment_id}"),
        )?;
        Ok(format!(
            "created {CONTROL_TYPE} {id}: {method} on {assignment_id} ({technique}, sample {sample_size}, {frequency})"
        ))
    }

    /// A gauge must be registered measuring equipment, read through the Query Engine.
    pub(super) fn check_gauge(&self, gauge: &str) -> Result<Row, String> {
        let asset = self
            .fetch_object(ASSET_OBJECT_TYPE_NAME, gauge)
            .map_err(|_| format!("{gauge} is not registered equipment"))?;
        let class = asset.text("asset_class").unwrap_or_default();
        if class != "measuring_equipment" {
            return Err(format!(
                "{gauge} is {}, not measuring equipment",
                class.replace('_', " ")
            ));
        }
        Ok(asset)
    }

    /// Names the gauge an existing control uses, or replaces it.
    pub(in crate::scenario) fn set_control_gauge_inner(
        &mut self,
        control_id: &str,
        gauge: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let control = self.fetch_quality(CONTROL_TYPE, control_id)?;
        self.check_gauge(gauge)?;
        let old = control.text("gauge").unwrap_or_else(|| "none".to_owned());
        if old == gauge {
            return Err(format!("{control_id} already uses {gauge}"));
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "gauge".to_owned(),
            PropertyChange::Set(reference_value(gauge)),
        );
        self.update_quality_object(
            &ObjectId::new(control_id),
            changes,
            "quality.control.gauge",
            format!("gauge={old}"),
            format!("gauge={gauge}"),
        )?;
        Ok(format!("{control_id}: gauge {old} -> {gauge}"))
    }

    /// The gauge line of a control in the Control Plan, and a finding when the gauge is
    /// not in service.
    fn gauge_line(&self, control: &Row, findings: &mut Vec<String>) -> Option<String> {
        let (gauge, asset) = self.control_gauge(control)?;
        Some(match asset {
            Some(asset) => {
                let status = asset.text("status").unwrap_or_default();
                if status != "in_service" {
                    findings.push(format!(
                        "{} uses {gauge} {} ({status})",
                        control.id,
                        asset.text("identity_label").unwrap_or_default()
                    ));
                }
                format!(
                    "        gauge: {gauge} {} ({status}, calibration due {})",
                    asset.text("identity_label").unwrap_or_default(),
                    asset
                        .text("next_calibration_due")
                        .unwrap_or_else(|| "not set".to_owned())
                )
            }
            None => format!("        gauge: {gauge} (not readable at this point)"),
        })
    }

    /// The gauge a control names and, when it can be read, its equipment record. The text
    /// Control Plan and the Control Plan page both use this, so they always agree.
    pub(super) fn control_gauge(&self, control: &Row) -> Option<(String, Option<Row>)> {
        let gauge = control.text("gauge")?;
        let asset = self.fetch_object(ASSET_OBJECT_TYPE_NAME, &gauge).ok();
        Some((gauge, asset))
    }

    /// The Control Plan of every active assignment, or of one subject's assignments,
    /// grouped by subject, followed by the characteristics that need a control and have none.
    pub fn show_control_plan(&mut self, subject_id: Option<&str>) -> Result<String, String> {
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
        let mut controls = BTreeMap::<String, Vec<Row>>::new();
        for control in rows(&self.query_quality(CONTROL_TYPE, None, None)?) {
            if let Some(assignment) = control.text("assignment") {
                controls.entry(assignment).or_default().push(control);
            }
        }

        let mut output = String::from("Control Plan\n");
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

        let mut gaps = Vec::new();
        let mut gauge_findings = Vec::new();
        let mut controlled = 0;
        for ((subject_name, subject), assignments) in &by_subject {
            let _ = writeln!(output, "  {subject_name} ({subject})");
            for assignment in assignments {
                let characteristic_id = assignment.text("characteristic").unwrap_or_default();
                let characteristic = characteristics.get(&characteristic_id);
                let significance = characteristic
                    .and_then(|row| row.text("significance"))
                    .filter(|significance| significance != "none");
                let _ = write!(
                    output,
                    "    {} {}",
                    assignment.id,
                    name(&characteristics, &characteristic_id)
                );
                if let Some(significance) = &significance {
                    let _ = write!(output, " [{significance}]");
                }
                if let Some(requirement) = assignment.text("requirement") {
                    let unit = characteristic
                        .and_then(|row| row.text("unit"))
                        .map(|unit| format!(" ({unit})"))
                        .unwrap_or_default();
                    let _ = write!(output, ", requirement: {requirement}{unit}");
                }
                output.push('\n');
                match controls.get(&assignment.id) {
                    Some(list) => {
                        controlled += 1;
                        for control in list {
                            let _ = writeln!(
                                output,
                                "      {} {}: {}, sample {}, {}; reaction: {}",
                                control.id,
                                control.text("method").unwrap_or_default(),
                                control.text("technique").unwrap_or_default(),
                                control.text("sample_size").unwrap_or_default(),
                                control.text("frequency").unwrap_or_default(),
                                control.text("reaction").unwrap_or_default()
                            );
                            if let Some(line) = self.gauge_line(control, &mut gauge_findings) {
                                let _ = writeln!(output, "{line}");
                            }
                        }
                    }
                    None => {
                        output.push_str("      no control\n");
                        if let Some(significance) = significance
                            .as_deref()
                            .filter(|significance| NEEDS_CONTROL.contains(significance))
                        {
                            gaps.push(format!(
                                "{} {} [{significance}] @ {subject_name}",
                                assignment.id,
                                name(&characteristics, &characteristic_id)
                            ));
                        }
                    }
                }
            }
        }

        let _ = writeln!(
            output,
            "  {controlled} of {} active assignment(s) have a control",
            assignments.len()
        );
        if gaps.is_empty() {
            output.push_str(
                "  every legal, safety, special or critical characteristic has a control\n",
            );
        } else {
            let _ = writeln!(
                output,
                "  GAP: {} legal, safety, special or critical characteristic(s) without a control:",
                gaps.len()
            );
            for gap in gaps {
                let _ = writeln!(output, "    {gap}");
            }
        }
        if !gauge_findings.is_empty() {
            let _ = writeln!(
                output,
                "  FINDING: {} control(s) use a gauge that is not in service:",
                gauge_findings.len()
            );
            for finding in gauge_findings {
                let _ = writeln!(output, "    {finding}");
            }
        }
        Ok(output)
    }
}
