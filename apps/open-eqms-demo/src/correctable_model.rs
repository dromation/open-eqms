//! What can be written over besides the registers: the records of daily work that are typed by
//! hand and so are now and then typed wrongly. They are described like a register, so one
//! command and one form serve them all; the rules of each are checked where they are written.

use crate::activity_model::{ACTIVITY_TYPE, KINDS};
use crate::claims_model::{CLAIM_TYPE, PATTERN_IDS};
use crate::operations_model::{
    CUSTOMER_TYPE, DISPOSITIONS, DOWNTIME_REASONS, DOWNTIME_TYPE, LOT_ISSUE_TYPE, LOT_TYPE,
    MAINTENANCE_KINDS, MAINTENANCE_TYPE, MEETING_ITEM_TYPE, PRODUCTION_ORDER_TYPE,
    SALES_ORDER_TYPE, SHIFT_OUTCOMES, SHIFT_TYPE, WASTE_TYPE,
};
use crate::records_model::{
    CALIBRATION_RESULTS, CALIBRATION_TYPE, CHECK_KINDS, CHECK_RESULTS, DELIVERY_TYPE,
    RECEIVING_RESULTS, RECEIVING_TYPE, REVIEW_TYPE, SAMPLE_CHECK_TYPE,
};
use crate::registers_model::{field, Register, RegisterKind, CORRECT_LABEL};

const TEXT: RegisterKind = RegisterKind::Text;
const COUNT: RegisterKind = RegisterKind::Number(1.0, 1_000_000_000.0);
const AMOUNT: RegisterKind = RegisterKind::Number(0.0, 1_000_000_000_000.0);
// A limit or a measured value may lie below zero.
const MEASURE: RegisterKind = RegisterKind::Number(-1_000_000_000_000.0, 1_000_000_000_000.0);

const fn record(
    slug: &'static str,
    type_name: &'static str,
    singular: &'static str,
    primary_label: &'static str,
    fields: &'static [crate::registers_model::RegisterField],
) -> Register {
    Register {
        slug,
        type_name,
        page: "",
        title: "",
        singular,
        description: "",
        primary: "title",
        primary_label,
        fields,
        statuses: &[],
        unique: false,
        new_label: "",
        status_label: CORRECT_LABEL,
    }
}

pub const CORRECTABLE: [Register; 17] = [
    record(
        "maintenance",
        MAINTENANCE_TYPE,
        "piece of maintenance",
        "Task",
        &[
            field(
                "kind",
                "Kind",
                RegisterKind::Choice(&MAINTENANCE_KINDS),
                true,
            ),
            field("planned", "Planned (YYYY-MM-DD)", TEXT, true),
        ],
    ),
    record(
        "activity",
        ACTIVITY_TYPE,
        "activity",
        "What happened",
        &[
            field("kind", "Kind", RegisterKind::Choice(&KINDS), true),
            field("date", "Date (YYYY-MM-DD)", TEXT, true),
            field("produced", "Made", AMOUNT, false),
            field("scrap", "Scrap", AMOUNT, false),
            field("note", "Note", TEXT, false),
        ],
    ),
    Register {
        primary: "",
        ..record(
            "shift",
            SHIFT_TYPE,
            "shift report",
            "",
            &[
                field("date", "Date (YYYY-MM-DD)", TEXT, true),
                field("shift", "Shift", TEXT, true),
                field(
                    "outcome",
                    "How it went",
                    RegisterKind::Choice(&SHIFT_OUTCOMES),
                    true,
                ),
                field("quantity", "Quantity", AMOUNT, false),
                field("note", "Note", TEXT, false),
            ],
        )
    },
    // Nor has a mass of waste.
    Register {
        primary: "",
        ..record(
            "waste",
            WASTE_TYPE,
            "waste record",
            "",
            &[
                field(
                    "mass_kg",
                    "Mass (kg)",
                    RegisterKind::Number(0.001, 1_000_000.0),
                    true,
                ),
                field(
                    "disposition",
                    "What becomes of it",
                    RegisterKind::Choice(&DISPOSITIONS),
                    true,
                ),
                field("stream", "Waste stream", TEXT, true),
                field("contractor", "Taken away by", TEXT, false),
            ],
        )
    },
    // A stop has no name of its own.
    Register {
        primary: "",
        ..record(
            "downtime",
            DOWNTIME_TYPE,
            "stop of a machine",
            "",
            &[
                field("minutes", "Minutes stopped", COUNT, true),
                field(
                    "reason",
                    "Why",
                    RegisterKind::Choice(&DOWNTIME_REASONS),
                    true,
                ),
                field("date", "Date (YYYY-MM-DD)", TEXT, false),
                field("note", "Note", TEXT, false),
            ],
        )
    },
    record(
        "receiving",
        RECEIVING_TYPE,
        "receiving inspection",
        "Material",
        &[
            field("supplier", "Supplier", TEXT, true),
            field("delivery_note", "Delivery note", TEXT, false),
            field("date", "Date (YYYY-MM-DD)", TEXT, true),
            field("delivered", "Pieces delivered", COUNT, true),
            field("checked", "Pieces checked", COUNT, true),
            field(
                "result",
                "Result",
                RegisterKind::Choice(&RECEIVING_RESULTS),
                true,
            ),
            field("findings", "Findings", TEXT, false),
            field("inspector", "Inspector", TEXT, false),
        ],
    ),
    record(
        "sample-check",
        SAMPLE_CHECK_TYPE,
        "check of a sample",
        "Characteristic",
        &[
            field("kind", "Kind", RegisterKind::Choice(&CHECK_KINDS), true),
            field("subject", "Product or order", TEXT, true),
            field("sample", "Sample number", TEXT, true),
            field("date", "Date (YYYY-MM-DD)", TEXT, true),
            field("nominal", "Nominal", MEASURE, false),
            field("lower", "Lower limit", MEASURE, false),
            field("upper", "Upper limit", MEASURE, false),
            field("measured", "Measured", MEASURE, false),
            field("unit", "Unit", TEXT, false),
            field(
                "result",
                "Result",
                RegisterKind::Choice(&CHECK_RESULTS),
                true,
            ),
            field("inspector", "Inspector", TEXT, false),
            field("note", "Note", TEXT, false),
        ],
    ),
    record(
        "lot",
        LOT_TYPE,
        "lot",
        "Material or product",
        &[
            field("lot", "Lot number", TEXT, true),
            field("received", "Received (YYYY-MM-DD)", TEXT, true),
            field("quantity", "Quantity received", COUNT, true),
            field("location", "Location", TEXT, false),
            field("supplier", "Supplier", TEXT, false),
            field("expires", "Expires (YYYY-MM-DD)", TEXT, false),
        ],
    ),
    // An issue has no name; what is left of its lot follows its quantity.
    Register {
        primary: "",
        ..record(
            "issue",
            LOT_ISSUE_TYPE,
            "issue from a lot",
            "",
            &[
                field("date", "Date (YYYY-MM-DD)", TEXT, true),
                field("quantity", "Quantity issued", COUNT, true),
                field(
                    "order",
                    "For production order",
                    RegisterKind::Record("order"),
                    false,
                ),
                field("deviation", "Reason for the deviation", TEXT, false),
            ],
        )
    },
    record(
        "delivery",
        DELIVERY_TYPE,
        "delivery",
        "Delivery note",
        &[
            field("date", "Date (YYYY-MM-DD)", TEXT, true),
            field("quantity", "Pieces", COUNT, true),
            field("carrier", "Carrier", TEXT, false),
        ],
    ),
    record(
        "calibration",
        CALIBRATION_TYPE,
        "calibration",
        "Equipment",
        &[
            field("date", "Calibrated (YYYY-MM-DD)", TEXT, true),
            field("next_due", "Next due (YYYY-MM-DD)", TEXT, true),
            field(
                "result",
                "Result",
                RegisterKind::Choice(&CALIBRATION_RESULTS),
                true,
            ),
            field("standard", "Standard", TEXT, false),
            field("performed_by", "Performed by", TEXT, false),
            field("certificate", "Certificate", TEXT, false),
        ],
    ),
    record(
        "management-review",
        REVIEW_TYPE,
        "management review",
        "Review",
        &[
            field("date", "Held (YYYY-MM-DD)", TEXT, true),
            field("attendees", "Attendees", TEXT, false),
            field("inputs", "What was looked at", TEXT, false),
            field("decisions", "Decisions", TEXT, false),
            field("actions", "Actions", TEXT, false),
            field("next", "Next review (YYYY-MM-DD)", TEXT, false),
        ],
    ),
    record(
        "meeting-item",
        MEETING_ITEM_TYPE,
        "meeting item",
        "Topic",
        &[
            field("raised", "Raised (YYYY-MM-DD)", TEXT, true),
            field("discussed", "Discussed (YYYY-MM-DD)", TEXT, false),
            field("plan", "Planned for (YYYY-MM-DD)", TEXT, false),
            field("realised", "Done (YYYY-MM-DD)", TEXT, false),
            field("line", "Line", TEXT, false),
            field("product", "Product", TEXT, false),
            field("work_order", "Work order", TEXT, false),
            field("customer", "Customer", TEXT, false),
            field("shift", "Shift", TEXT, false),
            field("responsible", "Responsible", TEXT, false),
            field("department", "Department", TEXT, false),
            field("comment", "Comment", TEXT, false),
            field(
                "cause",
                "Cause (man, machine, method, material, measurement, environment)",
                TEXT,
                false,
            ),
            field("downtime", "Standstill (minutes)", AMOUNT, false),
        ],
    ),
    record(
        "claim",
        CLAIM_TYPE,
        "claim",
        "Claim",
        &[
            field("customer", "Customer", TEXT, true),
            field("received", "Received (YYYY-MM-DD)", TEXT, true),
            field("reference", "Customer's number", TEXT, false),
            field("product", "Product", TEXT, false),
            field("quantity", "Quantity", AMOUNT, false),
            field("value", "Value", AMOUNT, false),
            field("description", "What was reported", TEXT, false),
            field(
                "pattern",
                "Pattern",
                RegisterKind::Choice(&PATTERN_IDS),
                true,
            ),
            field("line", "Line", TEXT, false),
            field("work_order", "Work order", TEXT, false),
        ],
    ),
    record(
        "order",
        PRODUCTION_ORDER_TYPE,
        "production order",
        "Order",
        &[
            field("product", "Product", TEXT, true),
            field("quantity", "Quantity", COUNT, true),
            field("due", "Due (YYYY-MM-DD)", TEXT, true),
            field("customer", "Customer", TEXT, false),
            field("work_order", "Work order", TEXT, false),
            field("mix", "Mix", TEXT, false),
            field("line", "Line", TEXT, false),
            field("planned_start", "Planned start (YYYY-MM-DD)", TEXT, false),
            field("planned_end", "Planned end (YYYY-MM-DD)", TEXT, false),
        ],
    ),
    record(
        "sales-order",
        SALES_ORDER_TYPE,
        "sales order",
        "Order number",
        &[
            field("date", "Order date (YYYY-MM-DD)", TEXT, true),
            field("delivery", "Delivery by (YYYY-MM-DD)", TEXT, true),
            field("product", "Product", TEXT, true),
            field("product_code", "Product code", TEXT, false),
            field("quantity", "Quantity", COUNT, true),
        ],
    ),
    // The name and the code stay: claims and orders name a customer by them.
    record(
        "customer",
        CUSTOMER_TYPE,
        "customer",
        "Customer",
        &[
            field("country", "Country", TEXT, false),
            field("contact", "Contact", TEXT, false),
            field("note", "Note", TEXT, false),
        ],
    ),
];

/// The option of a field on the command line, the same word as when the record was made.
pub fn option_name(slug: &str, name: &'static str) -> &'static str {
    match name {
        "received" if slug == "lot" => "date",
        "mass_kg" => "kg",
        "delivery_note" => "delivery-note",
        "performed_by" => "by",
        "next_due" => "next",
        "deviation" => "reason",
        "work_order" => "work-order",
        "planned_start" => "start",
        "planned_end" => "end",
        "product_code" => "product-code",
        "raised" => "date",
        "realised" => "done",
        other => other,
    }
}

pub fn correctable_of_slug(slug: &str) -> Option<&'static Register> {
    CORRECTABLE.iter().find(|known| known.slug == slug)
}

pub fn correctable_of_type(type_name: &str) -> Option<&'static Register> {
    CORRECTABLE
        .iter()
        .find(|known| known.type_name == type_name)
}
