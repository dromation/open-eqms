//! Demo content for 8D problem solving, following the owner's Open FMEA HTML version:
//! an 8D report is linked to a failure mode and has the steps D0 to D8 as text; its root
//! cause analysis is kept as entries, each either one answer of a 5-Why chain or one
//! Ishikawa (6M) finding. D4 names the PFMEA failure cause found to be the root cause.
//!
//! Like the other content modules this is data a Content Package would supply; the
//! closing rule lives in the demo commands, not in the Runtime.

use crate::quality_model::quality_type_ref;
use open_eqms_object_runtime::types::{
    ObjectTypeDefinition, PropertyDefinition, StructuralConstraints,
};
use open_eqms_runtime_contracts::PropertyValueKind;
use std::collections::BTreeMap;

pub const EIGHT_D_TYPE: &str = "quality.eight_d";
pub const ANALYSIS_ENTRY_TYPE: &str = "quality.analysis_entry";

/// The eight disciplines plus D0, in order.
pub const STEPS: [&str; 9] = ["D0", "D1", "D2", "D3", "D4", "D5", "D6", "D7", "D8"];

/// What each step is for, shown next to an empty step.
pub const STEP_TITLES: [&str; 9] = [
    "emergency response",
    "team",
    "problem description",
    "containment",
    "root cause",
    "permanent corrective action",
    "implementation and validation",
    "prevent recurrence (PFMEA, controls, instructions)",
    "closure and recognition",
];

pub const EIGHT_D_STATUSES: [&str; 3] = ["open", "in_progress", "closed"];

/// A 5-Why answer, or one of the Ishikawa 6M categories.
pub const ANALYSIS_KINDS: [&str; 7] = [
    "why",
    "man",
    "machine",
    "method",
    "material",
    "measurement",
    "environment",
];

/// Property name of a step, e.g. `d4` for D4.
pub fn step_property(step: &str) -> String {
    step.to_ascii_lowercase()
}

pub fn eight_d_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    let mut eight_d = vec![
        prop("failure_mode", PropertyValueKind::Reference, true),
        text("title", true),
        text("owner", true),
        text("team", true),
        choice("status", &EIGHT_D_STATUSES),
        prop("root_cause", PropertyValueKind::Reference, false),
    ];
    eight_d.extend(STEPS.iter().map(|step| text(&step_property(step), false)));
    vec![
        definition(EIGHT_D_TYPE, eight_d),
        definition(
            ANALYSIS_ENTRY_TYPE,
            vec![
                prop("eight_d", PropertyValueKind::Reference, true),
                choice("kind", &ANALYSIS_KINDS),
                prop("order", PropertyValueKind::Number, true),
                text("text", true),
            ],
        ),
    ]
}

fn definition(name: &str, properties: Vec<PropertyDefinition>) -> ObjectTypeDefinition {
    ObjectTypeDefinition::new(
        quality_type_ref(name),
        properties
            .into_iter()
            .map(|property| (property.name.clone(), property))
            .collect(),
        BTreeMap::new(),
        None,
    )
}

fn prop(name: &str, kind: PropertyValueKind, required: bool) -> PropertyDefinition {
    PropertyDefinition::new(name, kind, required, StructuralConstraints::default())
}

fn text(name: &str, required: bool) -> PropertyDefinition {
    PropertyDefinition::new(
        name,
        PropertyValueKind::Text,
        required,
        StructuralConstraints {
            min_length: Some(1),
            max_length: Some(2000),
            ..StructuralConstraints::default()
        },
    )
}

fn choice(name: &str, values: &[&str]) -> PropertyDefinition {
    PropertyDefinition::new(
        name,
        PropertyValueKind::EnumValue,
        true,
        StructuralConstraints {
            allowed_enum_values: values.iter().map(|value| (*value).to_owned()).collect(),
            ..StructuralConstraints::default()
        },
    )
}
