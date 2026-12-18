//! Demo content for customer claims (complaints): how a claim is worked through from the
//! first check of what the customer reported to its closure and the lessons learned, as the
//! owner's claims workflow does it. Only the shape and the logic of that workflow are kept;
//! no customer, part or figure of it is here. Like `operations_model`, this is data a Content
//! Package would supply.
//!
//! A claim has ten steps, made when the claim is added. Each step has a status, a person
//! responsible, a due date, a note and evidence (the record that shows it was done: a photo
//! in the file, an 8D report, a control chart). The state of the claim is worked out from its
//! steps when a page is shown, never stored. The team and the causes (the root cause table:
//! failure, cause, 5M+E, severity, focus and the action against it) are records of their own.

use crate::evidence_model::{choice, definition, prop, text};
use open_eqms_object_runtime::types::ObjectTypeDefinition;
use open_eqms_runtime_contracts::PropertyValueKind;

pub const CLAIM_TYPE: &str = "quality.claim";
pub const CLAIM_STEP_TYPE: &str = "quality.claim-step";
pub const CLAIM_MEMBER_TYPE: &str = "quality.claim-member";
pub const CLAIM_CAUSE_TYPE: &str = "quality.claim-cause";
/// The notice of poor quality that tells the line what was claimed.
pub const CLAIM_NOTICE_TYPE: &str = "quality.claim-notice";
/// The decision of the claims team on a claim.
pub const CLAIM_DECISION_TYPE: &str = "quality.claim-decision";

/// What a notice of poor quality is about.
pub const NOTICE_KINDS: [&str; 3] = ["claim", "scrap", "other"];

/// The patterns a claim is sorted by: the id, the words of the picture, and the words that give
/// the pattern away in what was reported. The first pattern whose words occur wins, so the
/// specific ones come before the broad ones.
pub const CLAIM_PATTERNS: [(&str, &str, &[&str]); 14] = [
    (
        "length",
        "Short length or quantity",
        &["too short", "short length", "short coil", "quantity short"],
    ),
    ("winding", "Winding and coils", &["winding", "wound"]),
    (
        "burnt",
        "Burnt spots and lumps",
        &["burnt", "burn mark", "lump"],
    ),
    ("coating", "Coating", &["coating", "slip layer"]),
    ("glued", "Glued together", &["glued", "stuck together"]),
    ("torn", "Torn or cracked", &["torn", "crack"]),
    (
        "contamination",
        "Dirt and contamination",
        &["dirt", "contamin"],
    ),
    ("packaging", "Packaging", &["packag", "carton", "pallet"]),
    (
        "labelling",
        "Labels and marking",
        &["ink-jet", "inkjet", "ink jet", "label", "marking"],
    ),
    (
        "mixup",
        "Wrong part or code",
        &["wrong", "mix-up", "mixed up"],
    ),
    ("deformed", "Deformed part", &["deform", "bent", "crushed"]),
    (
        "surface",
        "Surface defect",
        &["surface", "blister", "bubble", "scratch"],
    ),
    (
        "dimension",
        "Dimension deviation",
        &[
            "dimension",
            "tolerance",
            "oversize",
            "undersize",
            "too small",
            "too large",
        ],
    ),
    ("other", "Other", &[]),
];

/// The ids of the patterns.
pub const PATTERN_IDS: [&str; 14] = [
    "length",
    "winding",
    "burnt",
    "coating",
    "glued",
    "torn",
    "contamination",
    "packaging",
    "labelling",
    "mixup",
    "deformed",
    "surface",
    "dimension",
    "other",
];

/// The pattern the words of a report point to, `other` when none does.
pub fn pattern_of(text: &str) -> &'static str {
    let lower = text.to_lowercase();
    CLAIM_PATTERNS
        .iter()
        .find(|(_, _, words)| words.iter().any(|word| lower.contains(word)))
        .map_or("other", |(id, _, _)| id)
}

/// The words of the picture of a pattern.
pub fn pattern_name(id: &str) -> &'static str {
    CLAIM_PATTERNS
        .iter()
        .find(|(known, _, _)| *known == id)
        .map_or("Other", |(_, name, _)| name)
}

/// Where a step stands. A step that is skipped needs the reason in its note.
pub const STEP_STATUSES: [&str; 4] = ["open", "in_progress", "done", "skipped"];

/// The classes of cause of the 5M+E: man, machine, method, material, measurement,
/// environment.
pub const CAUSE_CATEGORIES: [&str; 6] = [
    "man",
    "machine",
    "method",
    "material",
    "measurement",
    "environment",
];

/// A claim worth more than this needs the deeper analysis (Ishikawa) and not only 5 Why. The
/// owner's rule of thumb in the unit of the claim value; a Content Package would set it.
pub const DEEP_ANALYSIS_ABOVE: f64 = 5000.0;

/// One step of the workflow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub id: &'static str,
    /// The part of the workflow it belongs to.
    pub group: &'static str,
    pub name: &'static str,
    /// A word or two under the picture of the step.
    pub short: &'static str,
    pub icon: &'static str,
    /// What to do, and what to put in as evidence.
    pub hint: &'static str,
}

/// The id of the last step, which only `close-claim` completes.
pub const END_STEP: &str = "end";

pub const STEPS: [Step; 10] = [
    Step {
        id: "1-1",
        group: "1 Intake",
        name: "Check the information and the sample",
        short: "Information",
        icon: "document",
        hint: "What was reported, how many, which part; photos of the claim and of the sample",
    },
    Step {
        id: "1-2",
        group: "1 Intake",
        name: "Check the technical documentation, parameters and drawing",
        short: "Drawing",
        icon: "compass",
        hint: "The drawing, the specification and the process parameters that apply",
    },
    Step {
        id: "1-3",
        group: "1 Intake",
        name: "Check the control charts and the production activities",
        short: "Charts",
        icon: "chart",
        hint: "The control charts and what was done in production in the time of the claim",
    },
    Step {
        id: "2-1",
        group: "2 Parts",
        name: "Receive the parts: quantity and sorting",
        short: "Receive",
        icon: "truck",
        hint: "The quantity received against the quantity claimed; sorting of the parts",
    },
    Step {
        id: "2-2",
        group: "2 Parts",
        name: "Visual inspection against the defect catalogue",
        short: "Visual",
        icon: "eye",
        hint: "Each defect found, named as in the defect catalogue",
    },
    Step {
        id: "2-3",
        group: "2 Parts",
        name: "Dimensional measurement",
        short: "Measure",
        icon: "caliper",
        hint: "The measurement report against the tolerances of the drawing",
    },
    Step {
        id: "3-1",
        group: "3 Cause and action",
        name: "Root cause analysis: 5 Why, Ishikawa for a large or hard claim",
        short: "Why",
        icon: "why",
        hint: "The 5 Why for each defect; Ishikawa when the claim is large or hard to solve",
    },
    Step {
        id: "3-2",
        group: "3 Cause and action",
        name: "Corrective action plan",
        short: "Actions",
        icon: "action",
        hint: "The cause table: each cause with its action, who and when",
    },
    Step {
        id: "3-3",
        group: "3 Cause and action",
        name: "8D report",
        short: "8D",
        icon: "eight",
        hint: "The 8D report that answers the customer",
    },
    Step {
        id: END_STEP,
        group: "4 Closure",
        name: "Closure and lessons learned",
        short: "Close",
        icon: "check",
        hint: "What was learned, for the FMEA, the control plan and the next claim",
    },
];

pub fn step_of(id: &str) -> Option<&'static Step> {
    STEPS.iter().find(|step| step.id == id)
}

pub fn claims_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![
        definition(
            CLAIM_TYPE,
            vec![
                text("title", true),
                text("customer", true),
                // The number the customer gave the claim.
                text("reference", false),
                text("product", false),
                prop("quantity", PropertyValueKind::Number, false),
                // What the claim is worth, in the unit the organization uses.
                prop("value", PropertyValueKind::Number, false),
                text("received", true),
                text("description", false),
                // The pattern of the defect, as the quality team sorts its claims.
                choice("pattern", &PATTERN_IDS),
                // The line and the work order the claimed parts came from.
                text("line", false),
                text("work_order", false),
                // The production order the claimed parts were made on (Operations).
                prop("order", PropertyValueKind::Reference, false),
                // What was learned, set when the claim is closed.
                text("lessons", false),
            ],
        ),
        definition(
            CLAIM_STEP_TYPE,
            vec![
                prop("claim", PropertyValueKind::Reference, true),
                text("step", true),
                choice("status", &STEP_STATUSES),
                text("responsible", false),
                text("due", false),
                text("note", false),
                text("evidence", false),
            ],
        ),
        definition(
            CLAIM_MEMBER_TYPE,
            vec![
                prop("claim", PropertyValueKind::Reference, true),
                text("name", true),
                text("role", true),
                text("department", false),
                text("contact", false),
            ],
        ),
        definition(
            CLAIM_NOTICE_TYPE,
            vec![
                prop("claim", PropertyValueKind::Reference, true),
                // 1-2026, 2-2026: the notices of the year in the order they were issued.
                text("number", true),
                choice("kind", &NOTICE_KINDS),
                text("date", true),
                text("content", true),
                prop("produced", PropertyValueKind::Number, false),
                prop("claimed", PropertyValueKind::Number, false),
                // The people told: shift leaders, line leaders, production specialist.
                text("informed", false),
                text("prepared_by", false),
            ],
        ),
        definition(
            CLAIM_DECISION_TYPE,
            vec![
                prop("claim", PropertyValueKind::Reference, true),
                text("date", true),
                choice("justified", &["yes", "no"]),
                choice("defect", &PATTERN_IDS),
                prop("credit", PropertyValueKind::Number, false),
                text("actions", false),
                choice("eight_d", &["required", "not_required"]),
            ],
        ),
        definition(
            CLAIM_CAUSE_TYPE,
            vec![
                prop("claim", PropertyValueKind::Reference, true),
                text("failure", true),
                text("cause", true),
                choice("category", &CAUSE_CATEGORIES),
                prop("severity", PropertyValueKind::Number, true),
                // Whether the cause is worked on first.
                choice("focus", &["yes", "no"]),
                text("action", true),
                text("responsible", false),
                text("due", false),
                text("comment", false),
            ],
        ),
    ]
}

/// A step that needs nothing more.
pub fn is_finished(status: &str) -> bool {
    matches!(status, "done" | "skipped")
}

/// How many steps are finished, of how many. `statuses` are in the order of `STEPS`.
pub fn progress(statuses: &[&str]) -> (usize, usize) {
    (
        statuses.iter().filter(|status| is_finished(status)).count(),
        STEPS.len(),
    )
}

/// The first step not yet finished, if any.
pub fn next_step(statuses: &[&str]) -> Option<&'static Step> {
    STEPS
        .iter()
        .zip(statuses)
        .find(|(_, status)| !is_finished(status))
        .map(|(step, _)| step)
}

/// Where a claim stands: closed once its last step is done, new while nothing was started,
/// in progress between.
pub fn claim_state(statuses: &[&str]) -> &'static str {
    let last = statuses.last().copied().unwrap_or("open");
    if last == "done" {
        "closed"
    } else if statuses
        .iter()
        .any(|status| *status != "open" && !status.is_empty())
    {
        "in progress"
    } else {
        "new"
    }
}

/// Whether a claim of this value needs the deeper analysis.
pub fn needs_deep_analysis(value: Option<f64>) -> bool {
    value.is_some_and(|value| value > DEEP_ANALYSIS_ABOVE)
}

/// Why a step cannot be set to `status` now, or `Ok`. `statuses` are those of all steps in
/// the order of `STEPS`; `causes` is how many causes the claim has; `note` is the note the
/// step would have.
pub fn can_set(
    step: &str,
    status: &str,
    statuses: &[&str],
    causes: usize,
    note: &str,
) -> Result<(), String> {
    let index = STEPS
        .iter()
        .position(|candidate| candidate.id == step)
        .ok_or_else(|| format!("{step} is not a step; steps: {}", step_ids()))?;
    if !STEP_STATUSES.contains(&status) {
        return Err(format!(
            "status {status} is not allowed; allowed: {}",
            STEP_STATUSES.join(", ")
        ));
    }
    if claim_state(statuses) == "closed" {
        return Err("the claim is closed; nothing changes any more".to_owned());
    }
    if step == END_STEP && status != "open" {
        return Err(
            "the last step is completed by close-claim, with the lessons learned".to_owned(),
        );
    }
    let old = statuses.get(index).copied().unwrap_or("open");
    if old == status {
        return Err(format!(
            "step {step} is already {}",
            status.replace('_', " ")
        ));
    }
    if status == "skipped" && note.trim().is_empty() {
        return Err("a step is skipped only with the reason in --note".to_owned());
    }
    if is_finished(status) {
        if step == "3-2" && status == "done" && causes == 0 {
            return Err(
                "the action plan needs at least one cause: use add-claim-cause first".to_owned(),
            );
        }
        if step == "3-3" && !statuses.get(index - 1).is_some_and(|s| is_finished(s)) {
            return Err("the 8D report follows the action plan: finish step 3-2 first".to_owned());
        }
    }
    Ok(())
}

/// Why a claim cannot be closed yet, or `Ok`.
pub fn can_close(statuses: &[&str], lessons: &str) -> Result<(), String> {
    if claim_state(statuses) == "closed" {
        return Err("the claim is already closed".to_owned());
    }
    if lessons.trim().is_empty() {
        return Err("the lessons learned are required to close a claim".to_owned());
    }
    let open = STEPS
        .iter()
        .zip(statuses)
        .filter(|(step, status)| step.id != END_STEP && !is_finished(status))
        .map(|(step, _)| step.id)
        .collect::<Vec<_>>();
    if open.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "steps not finished: {}; finish or skip them first",
            open.join(", ")
        ))
    }
}

pub fn step_ids() -> String {
    STEPS
        .iter()
        .map(|step| step.id)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(status: &str) -> Vec<&str> {
        vec![status; STEPS.len()]
    }

    #[test]
    fn the_steps_are_ten_in_four_parts_with_the_last_one_closing() {
        assert_eq!(STEPS.len(), 10);
        assert_eq!(STEPS.last().unwrap().id, END_STEP);
        let ids = STEPS.iter().map(|step| step.id).collect::<Vec<_>>();
        assert_eq!(
            ids,
            ["1-1", "1-2", "1-3", "2-1", "2-2", "2-3", "3-1", "3-2", "3-3", "end"]
        );
        assert!(STEPS.iter().all(|step| !step.hint.is_empty()));
        assert_eq!(step_of("2-2").unwrap().short, "Visual");
        assert!(step_of("9-9").is_none());
    }

    #[test]
    fn a_claim_is_new_then_in_progress_then_closed() {
        let mut statuses = all("open");
        assert_eq!(claim_state(&statuses), "new");
        assert_eq!(next_step(&statuses).unwrap().id, "1-1");
        statuses[0] = "done";
        statuses[1] = "skipped";
        assert_eq!(claim_state(&statuses), "in progress");
        assert_eq!(progress(&statuses), (2, 10));
        assert_eq!(next_step(&statuses).unwrap().id, "1-3");
        assert_eq!(claim_state(&all("done")), "closed");
        assert!(next_step(&all("done")).is_none());
    }

    #[test]
    fn a_step_follows_the_rules_of_the_workflow() {
        let statuses = all("open");
        assert!(can_set("1-1", "done", &statuses, 0, "").is_ok());
        assert!(can_set("1-1", "open", &statuses, 0, "")
            .unwrap_err()
            .contains("already"));
        assert!(can_set("9-9", "done", &statuses, 0, "")
            .unwrap_err()
            .contains("not a step"));
        assert!(can_set("1-1", "late", &statuses, 0, "")
            .unwrap_err()
            .contains("not allowed"));
        // Skipping needs the reason.
        assert!(can_set("1-2", "skipped", &statuses, 0, " ")
            .unwrap_err()
            .contains("reason"));
        assert!(can_set("1-2", "skipped", &statuses, 0, "no drawing for this part").is_ok());
        // The plan needs a cause; the 8D follows the plan; the end is closed by close-claim.
        assert!(can_set("3-2", "done", &statuses, 0, "")
            .unwrap_err()
            .contains("cause"));
        assert!(can_set("3-2", "done", &statuses, 1, "").is_ok());
        assert!(can_set("3-3", "done", &statuses, 1, "")
            .unwrap_err()
            .contains("3-2"));
        let mut planned = all("open");
        planned[7] = "done";
        assert!(can_set("3-3", "done", &planned, 1, "").is_ok());
        assert!(can_set("end", "done", &statuses, 1, "")
            .unwrap_err()
            .contains("close-claim"));
        // A closed claim changes no more.
        assert!(can_set("1-1", "in_progress", &all("done"), 1, "")
            .unwrap_err()
            .contains("closed"));
    }

    #[test]
    fn a_claim_closes_with_lessons_when_every_other_step_is_finished() {
        let mut statuses = all("done");
        statuses[9] = "open";
        assert!(can_close(&statuses, "").unwrap_err().contains("lessons"));
        assert!(can_close(&statuses, "check the gauge sooner").is_ok());
        statuses[4] = "in_progress";
        statuses[6] = "open";
        let message = can_close(&statuses, "x").unwrap_err();
        assert!(message.contains("2-2, 3-1"), "{message}");
        assert!(can_close(&all("done"), "x")
            .unwrap_err()
            .contains("already"));
    }

    #[test]
    fn a_large_claim_needs_the_deeper_analysis() {
        assert!(needs_deep_analysis(Some(5000.1)));
        assert!(!needs_deep_analysis(Some(5000.0)));
        assert!(!needs_deep_analysis(None));
    }
}
