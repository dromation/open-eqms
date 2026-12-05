//! Demo-level content for SPEC-008 (characteristics model), expressed as ordinary
//! Object Types and one Event Type. Nothing here is a Runtime concept: it is data a
//! Content Package would supply, registered by the demo application.

use open_eqms_event_engine::types::{
    EventTypeDefinition, EventTypeRef, PayloadConstraints, PayloadFieldDefinition,
};
use open_eqms_object_runtime::types::{
    ObjectTypeDefinition, ObjectTypeRef, PropertyDefinition, RelationCardinality,
    RelationDefinition, StructuralConstraints,
};
use open_eqms_runtime_contracts::PropertyValueKind;
use std::collections::{BTreeMap, BTreeSet};

pub const LEVEL_TYPE: &str = "quality.structure_level";
pub const SUBJECT_TYPE: &str = "quality.subject";
pub const CHARACTERISTIC_TYPE: &str = "quality.characteristic";
pub const ASSIGNMENT_TYPE: &str = "quality.assignment";
pub const DEPENDENCY_TYPE: &str = "quality.dependency";
pub const CONTROL_TYPE: &str = "quality.control";
pub const RECORDED_EVENT_TYPE: &str = "quality.recorded";

/// Relation type linking a Subject to the Subject it is part of.
pub const PART_OF: &str = "part-of";

pub const KINDS: [&str; 6] = [
    "product",
    "process",
    "system",
    "organizational",
    "human",
    "measurement_system",
];
pub const DOMAINS: [&str; 11] = [
    "mechanical",
    "dimensional",
    "chemical",
    "optical",
    "electrical",
    "electronic",
    "software",
    "thermal",
    "material",
    "functional",
    "other",
];
pub const SIGNIFICANCES: [&str; 5] = ["none", "legal", "safety", "special", "critical"];
pub const VALUE_SPACES: [&str; 4] = ["quantitative", "ordinal", "categorical", "boolean"];
pub const ROLES: [&str; 4] = ["required", "achieved", "observed", "controlled"];
pub const BASES: [&str; 6] = [
    "measured",
    "calculated",
    "declared",
    "assessed",
    "simulated",
    "inherited",
];

/// Every dependency points from the cause to the effect; the kind says how.
pub const DEPENDENCY_KINDS: [&str; 7] = [
    "influences",
    "constrains",
    "enables",
    "derives",
    "realizes",
    "evidences",
    "conflicts_with",
];
pub const EVIDENCE_STATUSES: [&str; 4] = [
    "known",
    "hypothesized",
    "statistically_observed",
    "experimentally_validated",
];
pub const EFFECT_DIRECTIONS: [&str; 3] = ["positive", "negative", "unspecified"];

/// How a characteristic is kept under control (the Control Plan's "control method").
pub const CONTROL_METHODS: [&str; 7] = [
    "spc_chart",
    "check_sheet",
    "full_inspection",
    "first_piece",
    "error_proofing",
    "audit",
    "other",
];

pub fn quality_type_ref(name: &str) -> ObjectTypeRef {
    ObjectTypeRef::new(name, 1)
}

pub fn quality_type_names() -> [&'static str; 6] {
    [
        LEVEL_TYPE,
        SUBJECT_TYPE,
        CHARACTERISTIC_TYPE,
        ASSIGNMENT_TYPE,
        DEPENDENCY_TYPE,
        CONTROL_TYPE,
    ]
}

pub fn recorded_event_type_ref() -> EventTypeRef {
    EventTypeRef::new(RECORDED_EVENT_TYPE, 1)
}

pub fn recorded_event_type_definition() -> EventTypeDefinition {
    let fields = [
        ("operation", PropertyValueKind::Text, true),
        ("object_id", PropertyValueKind::Reference, true),
        ("summary", PropertyValueKind::Text, true),
    ]
    .into_iter()
    .map(|(name, kind, required)| {
        (
            name.to_owned(),
            PayloadFieldDefinition::new(name, kind, required, PayloadConstraints::default()),
        )
    })
    .collect::<BTreeMap<_, _>>();
    EventTypeDefinition::new(recorded_event_type_ref(), fields)
}

pub fn quality_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![
        definition(
            LEVEL_TYPE,
            vec![
                prop("name", PropertyValueKind::Text, true),
                prop("rank", PropertyValueKind::Number, true),
            ],
            BTreeMap::new(),
        ),
        definition(
            SUBJECT_TYPE,
            vec![
                prop("name", PropertyValueKind::Text, true),
                prop("level", PropertyValueKind::Reference, true),
            ],
            BTreeMap::from([(
                PART_OF.to_owned(),
                RelationDefinition::new(PART_OF, RelationCardinality::new(0, Some(1))),
            )]),
        ),
        definition(
            CHARACTERISTIC_TYPE,
            vec![
                prop("name", PropertyValueKind::Text, true),
                enum_prop("kind", &KINDS, true),
                enum_prop("domain", &DOMAINS, false),
                enum_prop("significance", &SIGNIFICANCES, false),
                enum_prop("value_space", &VALUE_SPACES, true),
                prop("unit", PropertyValueKind::Text, false),
            ],
            BTreeMap::new(),
        ),
        definition(
            ASSIGNMENT_TYPE,
            vec![
                prop("characteristic", PropertyValueKind::Reference, true),
                prop("subject", PropertyValueKind::Reference, true),
                enum_prop("role", &ROLES, true),
                prop("requirement", PropertyValueKind::Text, false),
                prop("definition_version", PropertyValueKind::Number, true),
                prop("value", PropertyValueKind::Text, false),
                enum_prop("value_basis", &BASES, false),
                prop("value_reference", PropertyValueKind::Text, false),
                prop("assessor", PropertyValueKind::Text, false),
                prop("rationale", PropertyValueKind::Text, false),
                prop("ended_at", PropertyValueKind::DateTime, false),
                prop("ended_reason", PropertyValueKind::Text, false),
            ],
            BTreeMap::new(),
        ),
        definition(
            DEPENDENCY_TYPE,
            vec![
                prop("from", PropertyValueKind::Reference, true),
                prop("to", PropertyValueKind::Reference, true),
                enum_prop("kind", &DEPENDENCY_KINDS, true),
                enum_prop("evidence_status", &EVIDENCE_STATUSES, true),
                enum_prop("effect_direction", &EFFECT_DIRECTIONS, true),
                prop("note", PropertyValueKind::Text, false),
            ],
            BTreeMap::new(),
        ),
        definition(
            CONTROL_TYPE,
            vec![
                prop("assignment", PropertyValueKind::Reference, true),
                prop("technique", PropertyValueKind::Text, true),
                prop("sample_size", PropertyValueKind::Number, true),
                prop("frequency", PropertyValueKind::Text, true),
                enum_prop("method", &CONTROL_METHODS, true),
                prop("reaction", PropertyValueKind::Text, true),
                // The measuring equipment used (a registered asset); owner decision 2026-11-29.
                prop("gauge", PropertyValueKind::Reference, false),
            ],
            BTreeMap::new(),
        ),
    ]
}

fn definition(
    name: &str,
    properties: Vec<PropertyDefinition>,
    relations: BTreeMap<String, RelationDefinition>,
) -> ObjectTypeDefinition {
    ObjectTypeDefinition::new(
        quality_type_ref(name),
        properties
            .into_iter()
            .map(|property| (property.name.clone(), property))
            .collect(),
        relations,
        None,
    )
}

fn prop(name: &str, kind: PropertyValueKind, required: bool) -> PropertyDefinition {
    let constraints = if kind == PropertyValueKind::Text {
        StructuralConstraints {
            min_length: Some(1),
            max_length: Some(512),
            ..StructuralConstraints::default()
        }
    } else {
        StructuralConstraints::default()
    };
    PropertyDefinition::new(name, kind, required, constraints)
}

fn enum_prop(name: &str, values: &[&str], required: bool) -> PropertyDefinition {
    PropertyDefinition::new(
        name,
        PropertyValueKind::EnumValue,
        required,
        StructuralConstraints {
            allowed_enum_values: values
                .iter()
                .map(|value| (*value).to_owned())
                .collect::<BTreeSet<_>>(),
            ..StructuralConstraints::default()
        },
    )
}
