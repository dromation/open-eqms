//! Demo content for evidence and validation, after the Open FMEA HTML application's
//! "Evidence & Tests" and "Validation Trajectory" pages. Like `fmea_model`, this is data a
//! Content Package would supply.
//!
//! Evidence is a recorded proof (a test, a measurement, a capability study, ...) for one
//! PFMEA action or for one Control Plan control, with its result and date. A validation is
//! the verdict that an action was effective or not, based on one piece of that action's
//! evidence. Validations are separate Objects, so an action can be validated again later and
//! its trajectory stays readable.

use crate::quality_model::quality_type_ref;
use open_eqms_object_runtime::types::{
    ObjectTypeDefinition, PropertyDefinition, StructuralConstraints,
};
use open_eqms_runtime_contracts::PropertyValueKind;
use std::collections::BTreeMap;

pub const EVIDENCE_TYPE: &str = "quality.evidence";
pub const VALIDATION_TYPE: &str = "quality.validation";

pub const EVIDENCE_KINDS: [&str; 7] = [
    "test",
    "measurement",
    "capability_study",
    "audit",
    "inspection",
    "trial_run",
    "document",
];
pub const EVIDENCE_RESULTS: [&str; 3] = ["pass", "fail", "inconclusive"];
pub const VALIDATION_RESULTS: [&str; 2] = ["effective", "not_effective"];

pub fn evidence_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![
        definition(
            EVIDENCE_TYPE,
            vec![
                // Exactly one of the two is set; the command enforces it.
                prop("action", PropertyValueKind::Reference, false),
                prop("control", PropertyValueKind::Reference, false),
                text("title", true),
                choice("kind", &EVIDENCE_KINDS),
                choice("result", &EVIDENCE_RESULTS),
                text("date", true),
                text("reference", false),
            ],
        ),
        definition(
            VALIDATION_TYPE,
            vec![
                prop("action", PropertyValueKind::Reference, true),
                prop("evidence", PropertyValueKind::Reference, true),
                choice("result", &VALIDATION_RESULTS),
                text("date", true),
                text("note", false),
            ],
        ),
    ]
}

pub(crate) fn definition(name: &str, properties: Vec<PropertyDefinition>) -> ObjectTypeDefinition {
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

pub(crate) fn prop(name: &str, kind: PropertyValueKind, required: bool) -> PropertyDefinition {
    PropertyDefinition::new(name, kind, required, StructuralConstraints::default())
}

pub(crate) fn text(name: &str, required: bool) -> PropertyDefinition {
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

pub(crate) fn choice(name: &str, values: &[&str]) -> PropertyDefinition {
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
