//! Demo content for a Process FMEA, linked to the characteristics model and its Control
//! Plan. Like `quality_model`, this is data a Content Package would supply, plus one
//! business rule (Action Priority) that belongs to the package, not to the Runtime.
//!
//! The model follows the owner's Open FMEA HTML version (`apps/open_fmea/
//! open_fmea_html_version`): a failure mode is the non-fulfilment of an assigned
//! characteristic on a subject (process step) and carries its effect, effect level and
//! severity; a failure cause belongs to one failure mode, has a type, occurrence and
//! detection ratings, a status, the prevention control and optionally the Control Plan
//! control that detects it; actions are separate Objects linked to a cause. Risk is shown
//! both as RPN with the HTML version's levels and as AIAG-VDA Action Priority.

use crate::quality_model::quality_type_ref;
use open_eqms_object_runtime::types::{
    ObjectTypeDefinition, PropertyDefinition, StructuralConstraints,
};
use open_eqms_runtime_contracts::PropertyValueKind;
use std::collections::BTreeMap;

pub const FAILURE_MODE_TYPE: &str = "quality.failure_mode";
pub const FAILURE_CAUSE_TYPE: &str = "quality.failure_cause";
pub const ACTION_TYPE: &str = "quality.action";
pub const FUNCTION_TYPE: &str = "quality.function";
pub const POKA_YOKE_TYPE: &str = "quality.poka-yoke";

/// What a poka-yoke does, as Open FMEA names it.
pub const POKA_YOKE_KINDS: [&str; 3] = ["prevention", "detection", "prevention_and_detection"];
pub const POKA_YOKE_STATUSES: [&str; 4] = ["proposed", "planned", "implemented", "verified"];
pub const FUNCTION_STATUSES: [&str; 2] = ["active", "retired"];

/// Where the failure effect shows (Open FMEA HTML: Local, Subsequent, System, End Effect).
pub const EFFECT_LEVELS: [&str; 4] = ["local", "subsequent", "system", "end"];
/// Cause types used by the Open FMEA HTML version.
pub const CAUSE_TYPES: [&str; 5] = ["design", "external", "human", "material", "process"];
/// Status of an FMEA line (a cause), as in the Open FMEA HTML version.
pub const CAUSE_STATUSES: [&str; 3] = ["open", "in_progress", "closed"];
pub const ACTION_TYPES: [&str; 4] = ["design", "process", "detection", "supplier"];
pub const ACTION_STATUSES: [&str; 5] = ["open", "in_progress", "completed", "closed", "cancelled"];

/// Where the Action Priority rule comes from, printed with every FMEA view.
pub const ACTION_PRIORITY_SOURCE: &str = "AIAG-VDA FMEA Handbook (2019), Table AP";

pub fn fmea_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![
        definition(
            FAILURE_MODE_TYPE,
            vec![
                prop("assignment", PropertyValueKind::Reference, true),
                text("mode", true),
                text("effect", true),
                choice("effect_level", &EFFECT_LEVELS),
                rating("severity", true),
                // The catalog pattern the line was taken from, when it was.
                prop("pattern", PropertyValueKind::Reference, false),
            ],
        ),
        definition(
            FAILURE_CAUSE_TYPE,
            vec![
                prop("failure_mode", PropertyValueKind::Reference, true),
                text("cause", true),
                choice("cause_type", &CAUSE_TYPES),
                rating("occurrence", true),
                rating("detection", true),
                choice("status", &CAUSE_STATUSES),
                text("prevention", false),
                prop("detection_control", PropertyValueKind::Reference, false),
            ],
        ),
        definition(
            FUNCTION_TYPE,
            vec![
                text("name", true),
                // The design element or process step that carries the function.
                text("element", false),
                choice("status", &FUNCTION_STATUSES),
            ],
        ),
        definition(
            POKA_YOKE_TYPE,
            vec![
                prop("failure_mode", PropertyValueKind::Reference, true),
                prop("cause", PropertyValueKind::Reference, false),
                text("name", true),
                choice("kind", &POKA_YOKE_KINDS),
                text("mechanism", true),
                text("reaction", true),
                choice("status", &POKA_YOKE_STATUSES),
                // The share of the failures it must stop, per cent.
                prop("target", PropertyValueKind::Number, false),
            ],
        ),
        definition(
            ACTION_TYPE,
            vec![
                prop("cause", PropertyValueKind::Reference, true),
                text("title", true),
                choice("action_type", &ACTION_TYPES),
                text("responsible", true),
                text("due", true),
                choice("status", &ACTION_STATUSES),
            ],
        ),
    ]
}

/// Risk Priority Number, S x O x D.
pub fn rpn(severity: u8, occurrence: u8, detection: u8) -> u32 {
    u32::from(severity) * u32::from(occurrence) * u32::from(detection)
}

/// RPN level with the Open FMEA HTML version's thresholds.
pub fn rpn_level(rpn: u32) -> &'static str {
    match rpn {
        200.. => "Very High",
        100..=199 => "High",
        50..=99 => "Medium",
        _ => "Low",
    }
}

/// Action Priority for a Design or Process FMEA from severity, occurrence and detection
/// (each 1 to 10). Returns `None` for a rating outside 1..=10.
pub fn action_priority(severity: u8, occurrence: u8, detection: u8) -> Option<char> {
    if ![severity, occurrence, detection]
        .iter()
        .all(|rating| (1..=10).contains(rating))
    {
        return None;
    }
    // Columns: detection 7-10, 5-6, 2-4, 1.
    let column = match detection {
        7..=10 => 0,
        5..=6 => 1,
        2..=4 => 2,
        _ => 3,
    };
    let row: [char; 4] = match (severity, occurrence) {
        (_, 1) | (1, _) => ['L'; 4],
        (9..=10, 8..=10) | (9..=10, 6..=7) => ['H', 'H', 'H', 'H'],
        (9..=10, 4..=5) => ['H', 'H', 'H', 'M'],
        (9..=10, _) => ['H', 'M', 'L', 'L'],
        (7..=8, 8..=10) => ['H', 'H', 'H', 'H'],
        (7..=8, 6..=7) => ['H', 'H', 'H', 'M'],
        (7..=8, 4..=5) => ['H', 'M', 'M', 'M'],
        (7..=8, _) => ['M', 'M', 'L', 'L'],
        (4..=6, 8..=10) => ['H', 'H', 'M', 'M'],
        (4..=6, 6..=7) => ['M', 'M', 'M', 'L'],
        (4..=6, 4..=5) => ['M', 'L', 'L', 'L'],
        (4..=6, _) => ['L'; 4],
        (_, 8..=10) => ['M', 'M', 'L', 'L'],
        _ => ['L'; 4],
    };
    Some(row[column])
}

/// Parses a 1..=10 rating given on the command line.
pub fn parse_rating(name: &str, value: &str) -> Result<u8, String> {
    value
        .parse::<u8>()
        .ok()
        .filter(|rating| (1..=10).contains(rating))
        .ok_or_else(|| format!("--{name} must be a whole number from 1 to 10, got {value}"))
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
            max_length: Some(512),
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

pub(crate) fn rating(name: &str, required: bool) -> PropertyDefinition {
    PropertyDefinition::new(
        name,
        PropertyValueKind::Number,
        required,
        StructuralConstraints {
            min_number: Some(1.0),
            max_number: Some(10.0),
            ..StructuralConstraints::default()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::{action_priority, rpn, rpn_level};

    #[test]
    fn rpn_levels_follow_the_open_fmea_html_thresholds() {
        assert_eq!(rpn(8, 4, 3), 96);
        assert_eq!(rpn_level(rpn(8, 4, 3)), "Medium");
        assert_eq!(rpn_level(49), "Low");
        assert_eq!(rpn_level(50), "Medium");
        assert_eq!(rpn_level(100), "High");
        assert_eq!(rpn_level(200), "Very High");
        assert_eq!(rpn_level(1000), "Very High");
    }

    /// The full table, row by row: severity band, occurrence band, then the priority for
    /// detection 7-10, 5-6, 2-4 and 1. Checked against the handbook's Table AP.
    const TABLE: [(u8, u8, &str); 17] = [
        (9, 8, "HHHH"),
        (9, 6, "HHHH"),
        (9, 4, "HHHM"),
        (9, 2, "HMLL"),
        (7, 8, "HHHH"),
        (7, 6, "HHHM"),
        (7, 4, "HMMM"),
        (7, 2, "MMLL"),
        (4, 8, "HHMM"),
        (4, 6, "MMML"),
        (4, 4, "MLLL"),
        (4, 2, "LLLL"),
        (2, 8, "MMLL"),
        (2, 6, "LLLL"),
        (2, 4, "LLLL"),
        (2, 2, "LLLL"),
        (1, 10, "LLLL"),
    ];

    #[test]
    fn action_priority_follows_the_aiag_vda_table_in_every_band() {
        let severity_band = |low: u8| -> std::ops::RangeInclusive<u8> {
            match low {
                9 => 9..=10,
                7 => 7..=8,
                4 => 4..=6,
                2 => 2..=3,
                _ => 1..=1,
            }
        };
        let occurrence_band = |low: u8| -> std::ops::RangeInclusive<u8> {
            match low {
                8 => 8..=10,
                6 => 6..=7,
                4 => 4..=5,
                2 => 2..=3,
                _ => 1..=10,
            }
        };
        let detection_bands = [7..=10, 5..=6, 2..=4, 1..=1];
        for (severity_low, occurrence_low, expected) in TABLE {
            for severity in severity_band(severity_low) {
                for occurrence in occurrence_band(occurrence_low) {
                    for (detections, priority) in detection_bands.iter().zip(expected.chars()) {
                        for detection in detections.clone() {
                            let expected = if occurrence == 1 { 'L' } else { priority };
                            assert_eq!(
                                action_priority(severity, occurrence, detection),
                                Some(expected),
                                "S{severity} O{occurrence} D{detection}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn occurrence_one_is_always_low_and_ratings_outside_the_scale_are_refused() {
        for severity in 1..=10 {
            for detection in 1..=10 {
                assert_eq!(action_priority(severity, 1, detection), Some('L'));
            }
        }
        assert_eq!(action_priority(0, 5, 5), None);
        assert_eq!(action_priority(5, 11, 5), None);
    }
}
