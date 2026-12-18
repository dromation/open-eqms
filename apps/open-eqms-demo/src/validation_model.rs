//! The validation trajectory after the owner's Open FMEA HTML application: a validation test
//! (a test of a design or a process) goes through the six stages of the life of a product,
//! each stage not started, in execution, completed or overdue, and is linked to the lines of
//! the FMEA it is meant to prove. Like `catalog_model`, the type is what a Content Package
//! would supply; no test is built in.

use crate::evidence_model::{choice, definition, prop, text};
use open_eqms_object_runtime::types::ObjectTypeDefinition;
use open_eqms_runtime_contracts::PropertyValueKind;

pub const VALIDATION_TEST_TYPE: &str = "validation.test";

/// The stages of the trajectory, in order: the property name and the name shown.
pub const STAGES: [(&str, &str); 6] = [
    ("concept", "Concept"),
    ("design", "Design"),
    ("prototype", "Prototype"),
    ("verification", "Verification"),
    ("validation", "Validation"),
    ("release", "Release"),
];

pub const STAGE_STATES: [&str; 4] = ["not_started", "in_execution", "completed", "overdue"];

pub const TEST_KINDS: [&str; 5] = [
    "functional",
    "environmental",
    "durability",
    "reliability",
    "other",
];

/// The name of a stage state, as shown.
pub fn state_name(state: &str) -> &'static str {
    match state {
        "completed" => "Completed",
        "in_execution" => "In execution",
        "overdue" => "Overdue",
        _ => "Not started",
    }
}

/// Where a test stands, from its stages: all completed, any overdue, any begun, or only planned.
pub fn status_of(states: &[String]) -> &'static str {
    if !states.is_empty() && states.iter().all(|state| state == "completed") {
        "Completed"
    } else if states.iter().any(|state| state == "overdue") {
        "Overdue"
    } else if states.iter().any(|state| state != "not_started") {
        "In execution"
    } else {
        "Planned"
    }
}

pub fn validation_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    let mut properties = vec![
        text("name", true),
        choice("kind", &TEST_KINDS),
        // The ids of the failure modes and causes it proves, separated by commas.
        prop("linked", PropertyValueKind::Text, false),
        text("owner", false),
        text("due", false),
    ];
    properties.extend(STAGES.iter().map(|(stage, _)| choice(stage, &STAGE_STATES)));
    vec![definition(VALIDATION_TEST_TYPE, properties)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn states(list: &[&str]) -> Vec<String> {
        list.iter().map(|state| (*state).to_owned()).collect()
    }

    #[test]
    fn a_test_stands_where_its_stages_say() {
        assert_eq!(status_of(&states(&["not_started"; 6])), "Planned");
        assert_eq!(status_of(&states(&["completed"; 6])), "Completed");
        assert_eq!(
            status_of(&states(&["completed", "in_execution", "not_started"])),
            "In execution"
        );
        assert_eq!(
            status_of(&states(&["completed", "overdue", "in_execution"])),
            "Overdue"
        );
    }
}
