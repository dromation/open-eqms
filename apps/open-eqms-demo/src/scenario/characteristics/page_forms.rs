//! Forms for the page buttons of the risk and 8D pages that would otherwise leave a person at
//! a command line: every key is a pick list of the records, named in words.

use super::workspace::{choices, field, form, text_arg, text_opt};
use super::*;
use crate::eight_d_model::{ANALYSIS_KINDS, EIGHT_D_TYPE, GEMBA_RESULTS, STEPS};
use crate::evidence_model::{EVIDENCE_TYPE, VALIDATION_RESULTS};
use crate::fmea_model::{ACTION_TYPE, CAUSE_STATUSES, FAILURE_CAUSE_TYPE, FAILURE_MODE_TYPE};
use crate::measurement_query_adapter::recorded_values;
use crate::quality_model::{
    ASSIGNMENT_TYPE, CHARACTERISTIC_TYPE, CONTROL_TYPE, DEPENDENCY_KINDS, DOMAINS, KINDS, ROLES,
    SIGNIFICANCES, SUBJECT_TYPE, VALUE_SPACES,
};
use crate::view_model::{ActionForm, FieldArg, FieldKind, FormArg};

fn pick(label: &str, arg: FieldArg, kind: FieldKind, preset: &str, required: bool) -> FormArg {
    let preset = match &kind {
        FieldKind::Choice(options) if options.iter().any(|(value, _)| value == preset) => preset,
        _ => "",
    };
    field(label, arg, kind, preset, required)
}

fn one_to_ten() -> FieldKind {
    FieldKind::Choice((1..=10).map(|n| (n.to_string(), n.to_string())).collect())
}

fn merged(first: FieldKind, second: FieldKind) -> FieldKind {
    match (first, second) {
        (FieldKind::Choice(mut a), FieldKind::Choice(b)) => {
            a.extend(b);
            FieldKind::Choice(a)
        }
        (other, _) => other,
    }
}

fn nothing_yet(what: &str) -> String {
    format!("There is no {what} yet: add one first")
}

/// How many of the latest values the form offers; an older one is named in the command box.
const VALUES_OFFERED: usize = 100;

impl DemoApp {
    /// The form that marks one value of an assignment as wrong, or `None` when it has no value
    /// that still counts.
    pub(super) fn wrong_value_form_of(&self, assignment: &str) -> Option<ActionForm> {
        let through = self
            .view_position
            .unwrap_or_else(|| self.history.last_position());
        let values = recorded_values(&self.history, through)
            .into_iter()
            .filter(|value| value.assignment == assignment && value.wrong.is_none())
            .rev()
            .take(VALUES_OFFERED)
            .map(|value| {
                (
                    value.reading.to_string(),
                    format!(
                        "no. {}: {} ({}, {})",
                        value.reading, value.value, value.basis, value.reference
                    ),
                )
            })
            .collect::<Vec<_>>();
        if values.is_empty() {
            return None;
        }
        let of = self.load_quality_view().ok()?.assignment_label(assignment);
        Some(form(
            "Mark a wrong value",
            "mark-value-wrong",
            vec![
                FormArg::Fixed(assignment.to_owned()),
                field(
                    &format!("Wrong value of {}", of.replace(['[', ']'], "")),
                    FieldArg::Positional,
                    FieldKind::Choice(values),
                    "",
                    true,
                ),
                text_opt("Why is it wrong", "reason", true),
            ],
        ))
    }

    /// The same for a page button: the selection is an assignment, or the characteristic or
    /// the element of one; without one, the first assignment that has a value.
    fn wrong_value_form(&mut self, select: Option<&str>) -> Result<ActionForm, String> {
        let view = self.load_quality_view()?;
        let chosen = view.assignments.iter().filter(|assignment| {
            select.is_none_or(|id| {
                assignment.id == id
                    || assignment.text("characteristic").as_deref() == Some(id)
                    || assignment.text("subject").as_deref() == Some(id)
            })
        });
        let found = chosen
            .filter_map(|assignment| self.wrong_value_form_of(&assignment.id))
            .next();
        found.ok_or_else(|| "There is no recorded value to mark as wrong".to_owned())
    }

    /// The form of a button of the risk, the evidence and the 8D pages, or `None`.
    pub(super) fn page_forms(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        let preset = select.unwrap_or_default();
        let need = |kind: FieldKind, what: &str| match &kind {
            FieldKind::Choice(options) if options.is_empty() => Err(nothing_yet(what)),
            _ => Ok(kind),
        };
        Ok(Some(match button {
            "New chart" => self.chart_form(select)?,
            "Wrong value" => self.wrong_value_form(select)?,
            "Measure" => self.measure_form(select)?,
            "Measure study" => self.measure_study_form()?,
            "Type 1 study" => self.measure_type1_form()?,
            "Attribute study" => self.measure_attribute_form()?,
            "PDF report" => self.report_form(select)?,
            "Batch report" => self.batch_report_form()?,
            "Add evidence" => {
                let targets = merged(
                    self.object_choices(ACTION_TYPE, None)?,
                    self.object_choices(CONTROL_TYPE, None)?,
                );
                form(
                    "Add evidence",
                    "add-evidence",
                    vec![
                        pick(
                            "For the action or control",
                            FieldArg::Positional,
                            need(targets, "action or control")?,
                            preset,
                            true,
                        ),
                        text_arg("Title"),
                        field(
                            "Kind",
                            FieldArg::Option("kind"),
                            choices(&crate::evidence_model::EVIDENCE_KINDS),
                            "test",
                            true,
                        ),
                        field(
                            "Result",
                            FieldArg::Option("result"),
                            choices(&crate::evidence_model::EVIDENCE_RESULTS),
                            "pass",
                            true,
                        ),
                        text_opt("Date (YYYY-MM-DD)", "date", true),
                        text_opt("Reference", "reference", false),
                    ],
                )
            }
            "Validate" => form(
                "Validate the effectiveness of an action",
                "validate-action",
                vec![
                    pick(
                        "Action",
                        FieldArg::Positional,
                        need(self.object_choices(ACTION_TYPE, None)?, "action")?,
                        preset,
                        true,
                    ),
                    pick(
                        "Evidence",
                        FieldArg::Positional,
                        need(self.object_choices(EVIDENCE_TYPE, None)?, "evidence")?,
                        "",
                        true,
                    ),
                    field(
                        "Result",
                        FieldArg::Option("result"),
                        choices(&VALIDATION_RESULTS),
                        "effective",
                        true,
                    ),
                    text_opt("Date (YYYY-MM-DD)", "date", true),
                    text_opt("Note", "note", false),
                ],
            ),
            "Rate cause" => form(
                "Rate a cause again",
                "rate-failure-cause",
                vec![
                    pick(
                        "Cause",
                        FieldArg::Positional,
                        need(self.object_choices(FAILURE_CAUSE_TYPE, None)?, "cause")?,
                        preset,
                        true,
                    ),
                    pick(
                        "Occurrence (1-10)",
                        FieldArg::Option("occurrence"),
                        one_to_ten(),
                        "",
                        false,
                    ),
                    pick(
                        "Detection (1-10)",
                        FieldArg::Option("detection"),
                        one_to_ten(),
                        "",
                        false,
                    ),
                    pick(
                        "Detected by the control",
                        FieldArg::Option("detection-control"),
                        self.object_choices(CONTROL_TYPE, None)?,
                        "",
                        false,
                    ),
                    field(
                        "Status",
                        FieldArg::Option("status"),
                        choices(&CAUSE_STATUSES),
                        "",
                        false,
                    ),
                ],
            ),
            "Name the gauge" => form(
                "Name the gauge of a control",
                "set-control-gauge",
                vec![
                    pick(
                        "Control",
                        FieldArg::Positional,
                        need(self.object_choices(CONTROL_TYPE, None)?, "control")?,
                        preset,
                        true,
                    ),
                    pick(
                        "Gauge (asset)",
                        FieldArg::Positional,
                        need(self.asset_choices()?, "asset")?,
                        "",
                        true,
                    ),
                ],
            ),
            "New 8D" => form(
                "Open an 8D report",
                "open-8d",
                vec![
                    pick(
                        "Failure mode",
                        FieldArg::Positional,
                        need(
                            self.object_choices(FAILURE_MODE_TYPE, None)?,
                            "failure mode",
                        )?,
                        preset,
                        true,
                    ),
                    text_arg("Title"),
                    text_opt("Owner", "owner", true),
                    text_opt("Team", "team", true),
                ],
            ),
            "Write step" => form(
                "Write a step of the 8D",
                "set-8d-step",
                vec![
                    pick(
                        "8D report",
                        FieldArg::Positional,
                        need(self.object_choices(EIGHT_D_TYPE, None)?, "8D report")?,
                        preset,
                        true,
                    ),
                    pick("Step", FieldArg::Positional, choices(&STEPS), "", true),
                    text_arg("Text"),
                ],
            ),
            "Add analysis" => form(
                "Add to the analysis of an 8D",
                "add-8d-analysis",
                vec![
                    pick(
                        "8D report",
                        FieldArg::Positional,
                        need(self.object_choices(EIGHT_D_TYPE, None)?, "8D report")?,
                        preset,
                        true,
                    ),
                    pick(
                        "Kind (why, or one of the 5M+E)",
                        FieldArg::Positional,
                        choices(&ANALYSIS_KINDS),
                        "",
                        true,
                    ),
                    text_arg("Text"),
                    pick(
                        "Checked at the place (gemba)",
                        FieldArg::Option("gemba"),
                        choices(&GEMBA_RESULTS),
                        "",
                        false,
                    ),
                ],
            ),
            "Name root cause" => form(
                "Name the root cause of an 8D",
                "set-8d-root-cause",
                vec![
                    pick(
                        "8D report",
                        FieldArg::Positional,
                        need(self.object_choices(EIGHT_D_TYPE, None)?, "8D report")?,
                        preset,
                        true,
                    ),
                    pick(
                        "Cause",
                        FieldArg::Positional,
                        need(self.object_choices(FAILURE_CAUSE_TYPE, None)?, "cause")?,
                        "",
                        true,
                    ),
                ],
            ),
            "Close 8D" => form(
                "Close an 8D report",
                "close-8d",
                vec![pick(
                    "8D report",
                    FieldArg::Positional,
                    need(self.object_choices(EIGHT_D_TYPE, None)?, "8D report")?,
                    preset,
                    true,
                )],
            ),
            "New characteristic" => form(
                "New characteristic",
                "define-characteristic",
                vec![
                    text_arg("Name"),
                    field("Kind", FieldArg::Option("kind"), choices(&KINDS), "", true),
                    field(
                        "Value space",
                        FieldArg::Option("value-space"),
                        choices(&VALUE_SPACES),
                        "",
                        true,
                    ),
                    field(
                        "Domain",
                        FieldArg::Option("domain"),
                        choices(&DOMAINS),
                        "",
                        false,
                    ),
                    field(
                        "Significance",
                        FieldArg::Option("significance"),
                        choices(&SIGNIFICANCES),
                        "",
                        false,
                    ),
                    text_opt("Unit", "unit", false),
                ],
            ),
            "Assign to subject" => form(
                "Assign a characteristic to a subject",
                "assign-characteristic",
                vec![
                    pick(
                        "Characteristic",
                        FieldArg::Positional,
                        need(
                            self.object_choices(CHARACTERISTIC_TYPE, None)?,
                            "characteristic",
                        )?,
                        "",
                        true,
                    ),
                    pick(
                        "Subject",
                        FieldArg::Positional,
                        need(self.object_choices(SUBJECT_TYPE, None)?, "subject")?,
                        preset,
                        true,
                    ),
                    field("Role", FieldArg::Option("role"), choices(&ROLES), "", false),
                    text_opt("Requirement", "requirement", false),
                ],
            ),
            "New dependency" => {
                let assignments = need(
                    self.object_choices(ASSIGNMENT_TYPE, None)?,
                    "assignment of a characteristic",
                )?;
                form(
                    "New dependency between characteristics",
                    "add-dependency",
                    vec![
                        pick(
                            "Cause (assignment)",
                            FieldArg::Positional,
                            assignments.clone(),
                            preset,
                            true,
                        ),
                        pick(
                            "Effect (assignment)",
                            FieldArg::Positional,
                            assignments,
                            "",
                            true,
                        ),
                        pick(
                            "Kind",
                            FieldArg::Positional,
                            choices(&DEPENDENCY_KINDS),
                            "",
                            true,
                        ),
                        text_opt("Evidence", "evidence", false),
                        text_opt("Note", "note", false),
                    ],
                )
            }
            "New subject" => form(
                "New subject",
                "add-subject",
                vec![
                    text_arg("Name"),
                    pick(
                        "Level",
                        FieldArg::Positional,
                        self.level_choices()?,
                        "",
                        true,
                    ),
                    pick(
                        "Part of",
                        FieldArg::Option("parent"),
                        self.object_choices(SUBJECT_TYPE, None)?,
                        preset,
                        false,
                    ),
                ],
            ),
            _ => return Ok(None),
        }))
    }

    fn asset_choices(&self) -> Result<FieldKind, String> {
        Ok(FieldKind::Choice(
            rows(&self.query_assets_where(None)?)
                .into_iter()
                .map(|asset| {
                    let label = format!(
                        "{} {}",
                        asset.id,
                        asset.text("identity_label").unwrap_or_default()
                    );
                    (asset.id, label.trim().to_owned())
                })
                .collect(),
        ))
    }
}
