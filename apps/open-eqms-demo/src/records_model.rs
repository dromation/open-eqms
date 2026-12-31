//! Demo content for the records the departments pass on: receiving inspection of what was
//! delivered, visual and measured checks of samples, calibration of measuring equipment,
//! deliveries to the customer and the management review. Tolerances are given with each
//! measurement (the limits of the drawing or the customer's table); no standard's table is built in.

use crate::evidence_model::{choice, definition, prop, text};
use open_eqms_object_runtime::types::ObjectTypeDefinition;
use open_eqms_runtime_contracts::PropertyValueKind;

pub const RECEIVING_TYPE: &str = "quality.receiving-inspection";
pub const SAMPLE_CHECK_TYPE: &str = "quality.sample-check";
pub const CALIBRATION_TYPE: &str = "quality.calibration";
pub const DELIVERY_TYPE: &str = "operations.delivery";
pub const REVIEW_TYPE: &str = "quality.management-review";

pub const RECEIVING_RESULTS: [&str; 3] = ["accepted", "accepted_with_deviation", "rejected"];
pub const CHECK_KINDS: [&str; 2] = ["visual", "measurement"];
pub const CHECK_RESULTS: [&str; 2] = ["pass", "fail"];
pub const CALIBRATION_RESULTS: [&str; 3] = ["pass", "adjusted", "fail"];

pub fn records_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![
        definition(
            RECEIVING_TYPE,
            vec![
                // The material or product delivered.
                text("title", true),
                text("supplier", true),
                text("delivery_note", false),
                text("date", true),
                prop("delivered", PropertyValueKind::Number, true),
                prop("checked", PropertyValueKind::Number, true),
                choice("result", &RECEIVING_RESULTS),
                text("findings", false),
                text("inspector", false),
                // The sampling plan the pieces were taken by, and how many were defective.
                text("plan", false),
                prop("defective", PropertyValueKind::Number, false),
            ],
        ),
        definition(
            SAMPLE_CHECK_TYPE,
            vec![
                // The characteristic that was checked.
                text("title", true),
                choice("kind", &CHECK_KINDS),
                // The product or the order the sample is of.
                text("subject", true),
                text("sample", true),
                text("date", true),
                prop("nominal", PropertyValueKind::Number, false),
                prop("lower", PropertyValueKind::Number, false),
                prop("upper", PropertyValueKind::Number, false),
                prop("measured", PropertyValueKind::Number, false),
                text("unit", false),
                choice("result", &CHECK_RESULTS),
                text("inspector", false),
                text("note", false),
                prop("order", PropertyValueKind::Reference, false),
            ],
        ),
        definition(
            CALIBRATION_TYPE,
            vec![
                // The measuring equipment.
                text("title", true),
                text("date", true),
                text("next_due", true),
                choice("result", &CALIBRATION_RESULTS),
                text("standard", false),
                text("performed_by", false),
                text("certificate", false),
            ],
        ),
        definition(
            DELIVERY_TYPE,
            vec![
                // The delivery note number.
                text("title", true),
                prop("sales_order", PropertyValueKind::Reference, true),
                text("date", true),
                prop("quantity", PropertyValueKind::Number, true),
                text("carrier", false),
            ],
        ),
        definition(
            REVIEW_TYPE,
            vec![
                text("title", true),
                text("date", true),
                text("attendees", false),
                text("inputs", false),
                text("decisions", false),
                text("actions", false),
                text("next", false),
            ],
        ),
    ]
}
