//! Demo content for Operations, after the Operations, Production and Maintenance pages of
//! the owner's M1 design: production orders that run on machines, and maintenance of those
//! machines. Like `fmea_model`, this is data a Content Package would supply.
//!
//! A machine is a registered asset of the class `machine` (the asset register of the first
//! vertical slice); orders and maintenance point at it by its identity. What a machine is
//! doing now (running an order, in maintenance) is worked out when a page is shown, never
//! stored.

use crate::evidence_model::{choice, definition, prop, text};
use open_eqms_object_runtime::types::ObjectTypeDefinition;
use open_eqms_runtime_contracts::PropertyValueKind;

pub const PRODUCTION_ORDER_TYPE: &str = "operations.production-order";
pub const MAINTENANCE_TYPE: &str = "operations.maintenance";

/// Where an order or a piece of maintenance stands. The same four for both.
pub const STATUSES: [&str; 4] = ["planned", "in_progress", "completed", "cancelled"];
pub const MAINTENANCE_KINDS: [&str; 3] = ["preventive", "corrective", "inspection"];

/// The statuses a status can change to: a planned item starts or is cancelled, an item in
/// progress is completed or cancelled, and a completed or cancelled one stays so.
pub fn next_statuses(status: &str) -> &'static [&'static str] {
    match status {
        "planned" => &["in_progress", "cancelled"],
        "in_progress" => &["completed", "cancelled"],
        _ => &[],
    }
}

pub fn operations_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![
        definition(
            PRODUCTION_ORDER_TYPE,
            vec![
                text("title", true),
                text("product", true),
                prop("quantity", PropertyValueKind::Number, true),
                prop("done", PropertyValueKind::Number, true),
                text("due", true),
                // The machine the order runs on, a registered asset.
                prop("machine", PropertyValueKind::Reference, false),
                text("customer", false),
                choice("status", &STATUSES),
            ],
        ),
        definition(
            MAINTENANCE_TYPE,
            vec![
                text("title", true),
                prop("machine", PropertyValueKind::Reference, true),
                choice("kind", &MAINTENANCE_KINDS),
                text("planned", true),
                choice("status", &STATUSES),
            ],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finished_item_stays_finished() {
        assert_eq!(next_statuses("planned"), ["in_progress", "cancelled"]);
        assert_eq!(next_statuses("in_progress"), ["completed", "cancelled"]);
        assert!(next_statuses("completed").is_empty());
        assert!(next_statuses("cancelled").is_empty());
        assert!(STATUSES
            .iter()
            .flat_map(|status| next_statuses(status))
            .all(|next| STATUSES.contains(next)));
    }
}
