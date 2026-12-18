//! Demo content for the methods of strategic analysis: PESTEL (the factors outside the
//! organization) and SWOT (its strengths and weaknesses inside, its opportunities and threats
//! outside). Both are lists of weighed items; a SWOT item can name the PESTEL factor it comes from.

use crate::evidence_model::{choice, definition, prop, text};
use open_eqms_object_runtime::types::ObjectTypeDefinition;
use open_eqms_runtime_contracts::PropertyValueKind;

pub const ANALYSIS_ITEM_TYPE: &str = "strategy.analysis-item";
pub const METHODS: [&str; 2] = ["pestel", "swot"];
pub const PESTEL_FACTORS: [&str; 6] = [
    "political",
    "economic",
    "social",
    "technological",
    "environmental",
    "legal",
];
pub const SWOT_QUADRANTS: [&str; 4] = ["strength", "weakness", "opportunity", "threat"];
pub const DIRECTIONS: [&str; 3] = ["positive", "negative", "neutral"];

/// The categories of a method, in the order a page shows them.
pub fn categories(method: &str) -> &'static [&'static str] {
    match method {
        "pestel" => &PESTEL_FACTORS,
        _ => &SWOT_QUADRANTS,
    }
}

pub fn strategy_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![definition(
        ANALYSIS_ITEM_TYPE,
        vec![
            text("title", true),
            choice("method", &METHODS),
            // A factor of PESTEL or a quadrant of SWOT; the method decides which are allowed.
            text("category", true),
            // How much it matters, 1 to 5.
            prop("importance", PropertyValueKind::Number, true),
            text("direction", false),
            text("owner", false),
            text("note", false),
            text("review", false),
            // The PESTEL factor a SWOT item comes from.
            prop("source", PropertyValueKind::Reference, false),
        ],
    )]
}
