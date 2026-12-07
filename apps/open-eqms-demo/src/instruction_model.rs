//! Demo content for what Quality hands to the people doing the work: work instructions
//! and the trainings on them.
//!
//! A work instruction is an issued revision of the text derived from what is recorded for
//! one part or process (`scenario::characteristics::instructions`). A revision is never
//! changed; a new one is issued. A training says that one person was trained on one
//! revision.
//!
//! Like the other content modules this is data a Content Package would supply; the rules
//! live in the demo commands, not in the Runtime.

use crate::quality_model::quality_type_ref;
use open_eqms_object_runtime::types::{
    ObjectTypeDefinition, PropertyDefinition, StructuralConstraints,
};
use open_eqms_runtime_contracts::PropertyValueKind;
use std::collections::BTreeMap;

pub const INSTRUCTION_TYPE: &str = "quality.work_instruction";
pub const TRAINING_TYPE: &str = "quality.training";

/// The longest text one revision can hold.
pub const MAX_INSTRUCTION_LENGTH: usize = 20_000;

pub fn instruction_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![
        definition(
            INSTRUCTION_TYPE,
            vec![
                prop("subject", PropertyValueKind::Reference, true),
                prop("revision", PropertyValueKind::Number, true),
                text("content", MAX_INSTRUCTION_LENGTH, true),
            ],
        ),
        definition(
            TRAINING_TYPE,
            vec![
                prop("instruction", PropertyValueKind::Reference, true),
                text("person", 200, true),
                text("trained_on", 10, true),
                text("trainer", 200, false),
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

fn text(name: &str, longest: usize, required: bool) -> PropertyDefinition {
    PropertyDefinition::new(
        name,
        PropertyValueKind::Text,
        required,
        StructuralConstraints {
            min_length: Some(1),
            max_length: Some(longest),
            ..StructuralConstraints::default()
        },
    )
}
