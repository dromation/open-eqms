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
/// Pieces of an order that were scrapped, and why.
pub const SCRAP_TYPE: &str = "operations.scrap";
/// Time a machine did not produce, and why.
pub const DOWNTIME_TYPE: &str = "operations.downtime";

/// What a shift did on an order of the production plan: one entry per order and shift.
pub const SHIFT_TYPE: &str = "operations.shift-entry";
/// How a planned shift went: made as planned, made in part, not made, or still running into the next.
pub const SHIFT_OUTCOMES: [&str; 4] = ["realised", "partial", "not_realised", "continues"];

/// An item of a meeting: the daily production meeting or the weekly quality meeting.
pub const MEETING_ITEM_TYPE: &str = "operations.meeting-item";
pub const MEETINGS: [&str; 2] = ["production", "quality"];
/// What the item is about: a profile or a line in the daily log, an event in the quality log.
pub const MEETING_KINDS: [&str; 3] = ["profile", "line", "event"];

/// A customer with the code it has with us, and an order the customer placed (the order document).
pub const CUSTOMER_TYPE: &str = "operations.customer";
pub const SALES_ORDER_TYPE: &str = "operations.sales-order";
pub const SALES_STATUSES: [&str; 4] = ["open", "in_production", "delivered", "cancelled"];

/// The statuses an order of a customer can move to.
pub fn next_sales_statuses(status: &str) -> &'static [&'static str] {
    match status {
        "open" => &["in_production", "cancelled"],
        "in_production" => &["delivered", "cancelled"],
        _ => &[],
    }
}

/// A lot of a material or product in stock, and what was issued from it (first in, first out).
pub const LOT_TYPE: &str = "logistics.lot";
pub const LOT_ISSUE_TYPE: &str = "logistics.lot-issue";

/// Mass of scrapped material and what became of it: the waste record of a scrap report.
pub const WASTE_TYPE: &str = "operations.waste";

/// What became of scrapped material, in the order of the waste hierarchy (best first).
pub const DISPOSITIONS: [&str; 5] = ["reuse", "rework", "recycle", "recovery", "disposal"];

/// Whether the material stays in use in the plant (reuse, rework): it is then not waste and is
/// counted apart from what leaves, so nothing is counted twice as disposal.
pub fn stays_in_use(disposition: &str) -> bool {
    matches!(disposition, "reuse" | "rework")
}

/// Why pieces were scrapped.
pub const SCRAP_REASONS: [&str; 6] = ["material", "setup", "tool", "process", "handling", "other"];
/// Why a machine stood still.
pub const DOWNTIME_REASONS: [&str; 7] = [
    "breakdown",
    "changeover",
    "material_shortage",
    "no_operator",
    "quality_stop",
    "planned_stop",
    "other",
];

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
                // The production plan: the work order, the mix, the line and the plan.
                text("work_order", false),
                text("mix", false),
                text("line", false),
                text("planned_start", false),
                text("planned_end", false),
            ],
        ),
        definition(
            MEETING_ITEM_TYPE,
            vec![
                text("title", true),
                choice("meeting", &MEETINGS),
                // The day it was raised, the day it was discussed, planned and done.
                text("raised", true),
                text("discussed", false),
                text("plan", false),
                text("realised", false),
                text("kind", false),
                text("line", false),
                text("product", false),
                text("work_order", false),
                text("customer", false),
                text("shift", false),
                // How the work order went, as the shifts report it.
                text("status", false),
                text("responsible", false),
                text("department", false),
                text("comment", false),
                text("cause", false),
                prop("downtime", PropertyValueKind::Number, false),
                prop("order", PropertyValueKind::Reference, false),
            ],
        ),
        definition(
            CUSTOMER_TYPE,
            vec![
                text("title", true),
                text("code", true),
                text("country", false),
                text("contact", false),
                text("note", false),
            ],
        ),
        definition(
            SALES_ORDER_TYPE,
            vec![
                // The customer's own number of the order.
                text("title", true),
                prop("customer", PropertyValueKind::Reference, true),
                text("date", true),
                text("delivery", true),
                text("product", true),
                text("product_code", false),
                prop("quantity", PropertyValueKind::Number, true),
                choice("status", &SALES_STATUSES),
                // The production order that makes it.
                prop("order", PropertyValueKind::Reference, false),
            ],
        ),
        definition(
            LOT_TYPE,
            vec![
                // The material or product the lot is of.
                text("title", true),
                text("lot", true),
                text("received", true),
                prop("quantity", PropertyValueKind::Number, true),
                prop("remaining", PropertyValueKind::Number, true),
                text("location", false),
                text("supplier", false),
                // The last day it may be used, for what has one.
                text("expires", false),
            ],
        ),
        definition(
            LOT_ISSUE_TYPE,
            vec![
                prop("lot", PropertyValueKind::Reference, true),
                prop("quantity", PropertyValueKind::Number, true),
                text("date", true),
                prop("order", PropertyValueKind::Reference, false),
                // Why an older lot was passed over: present only for a deviation.
                text("deviation", false),
            ],
        ),
        definition(
            SHIFT_TYPE,
            vec![
                prop("order", PropertyValueKind::Reference, true),
                text("date", true),
                text("shift", true),
                choice("outcome", &SHIFT_OUTCOMES),
                prop("quantity", PropertyValueKind::Number, false),
                text("note", false),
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
        definition(
            SCRAP_TYPE,
            vec![
                prop("order", PropertyValueKind::Reference, true),
                prop("quantity", PropertyValueKind::Number, true),
                choice("reason", &SCRAP_REASONS),
                text("note", false),
                // The day the pieces were scrapped; without it they count in no day.
                text("date", false),
            ],
        ),
        definition(
            WASTE_TYPE,
            vec![
                // The scrap report this mass comes from; pieces are never converted to mass.
                prop("scrap", PropertyValueKind::Reference, true),
                prop("mass_kg", PropertyValueKind::Number, true),
                choice("disposition", &DISPOSITIONS),
                text("stream", true),
                // Who takes it away, for what leaves the plant.
                text("contractor", false),
            ],
        ),
        definition(
            DOWNTIME_TYPE,
            vec![
                prop("machine", PropertyValueKind::Reference, true),
                prop("minutes", PropertyValueKind::Number, true),
                choice("reason", &DOWNTIME_REASONS),
                // The order that was waiting, when it is known.
                prop("order", PropertyValueKind::Reference, false),
                // The day it stood; without it the stop cannot be used to foresee the next.
                text("date", false),
                text("note", false),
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
