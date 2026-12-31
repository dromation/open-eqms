//! Demo content for the documents that go from one department to another (or to the
//! customer): who makes each, who needs it, how often, and where the application makes it.
//! The register is recorded data; a starter set of the usual documents of a plant can be
//! loaded once and then changed like any record (a Content Package would supply it).

use crate::evidence_model::{definition, text};
use open_eqms_object_runtime::types::ObjectTypeDefinition;

pub const DEPARTMENT_DOCUMENT_TYPE: &str = "qms.department-document";

/// One usual document: title, from, to (comma separated), how often, and what in the
/// application makes it (a page or a command; empty when it does not yet).
pub struct StarterDocument {
    pub title: &'static str,
    pub from: &'static str,
    pub to: &'static str,
    pub when: &'static str,
    pub app: &'static str,
}

const fn doc(
    title: &'static str,
    from: &'static str,
    to: &'static str,
    when: &'static str,
    app: &'static str,
) -> StarterDocument {
    StarterDocument {
        title,
        from,
        to,
        when,
        app,
    }
}

pub const STARTER_DOCUMENTS: [StarterDocument; 26] = [
    doc(
        "Order of the customer",
        "Customer",
        "Sales",
        "per order",
        "page customers",
    ),
    doc(
        "Order confirmation",
        "Sales",
        "Customer",
        "per order",
        "report record <order of the customer> --for=<who>",
    ),
    doc(
        "Production plan",
        "Planning",
        "Production, Logistics, Quality",
        "weekly",
        "page production",
    ),
    doc(
        "Work order",
        "Planning",
        "Production",
        "per order",
        "page production",
    ),
    doc(
        "Shift report",
        "Production",
        "Planning, Quality",
        "per shift",
        "report-shift",
    ),
    doc(
        "Minutes of the daily meeting",
        "Production",
        "Management, Quality, Maintenance",
        "daily",
        "page meetings",
    ),
    doc(
        "Scrap report",
        "Production",
        "Quality, Planning",
        "per shift",
        "report-scrap",
    ),
    doc(
        "Downtime report",
        "Production",
        "Maintenance, Planning",
        "per shift",
        "report-downtime",
    ),
    doc(
        "Notice of poor quality",
        "Quality",
        "Production, Planning, Management",
        "per claim",
        "report record <notice> --for=<who>",
    ),
    doc(
        "Claim report (8D)",
        "Quality",
        "Customer, Management",
        "per claim",
        "report record <claim> --for=<who>",
    ),
    doc(
        "Minutes of the claims team",
        "Quality",
        "Management, Sales",
        "weekly",
        "report minutes <date> --for=<who>",
    ),
    doc(
        "Receiving inspection report",
        "Quality",
        "Purchasing, Logistics",
        "per delivery",
        "report record <inspection> --for=<who>",
    ),
    doc(
        "Visual inspection record",
        "Quality",
        "Production",
        "per sample",
        "report record <sample check> --for=<who>",
    ),
    doc(
        "Measurement report",
        "Quality",
        "Production, Customer",
        "per sample",
        "report record <sample check> --for=<who>",
    ),
    doc(
        "FMEA",
        "Engineering",
        "Production, Quality",
        "per project",
        "page pfmea",
    ),
    doc(
        "Control plan",
        "Quality",
        "Production",
        "per product",
        "page processctrl",
    ),
    doc(
        "PPAP package",
        "Quality",
        "Customer",
        "per product",
        "page ppap",
    ),
    doc(
        "MSA study",
        "Quality",
        "Engineering",
        "per study",
        "page msa",
    ),
    doc(
        "Calibration report",
        "Quality",
        "Production, Maintenance",
        "yearly",
        "report record <calibration> --for=<who>",
    ),
    doc(
        "Maintenance plan",
        "Maintenance",
        "Production, Planning",
        "yearly",
        "page maintenance",
    ),
    doc(
        "Work instruction",
        "Engineering",
        "Production",
        "per product",
        "page instructions",
    ),
    doc(
        "Training record",
        "HR",
        "Production, Quality",
        "per training",
        "page training",
    ),
    doc(
        "Lot receipt and issue record",
        "Logistics",
        "Production, Quality",
        "per lot",
        "page inventory",
    ),
    doc(
        "Delivery note",
        "Logistics",
        "Customer, Sales",
        "per shipment",
        "report record <delivery> --for=<who>",
    ),
    doc(
        "Management review",
        "Management",
        "All departments",
        "yearly",
        "report record <review> --for=<who>",
    ),
    doc(
        "Strategic analysis (PESTEL, SWOT)",
        "Management",
        "All departments",
        "yearly",
        "page swot",
    ),
];

pub fn docs_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![definition(
        DEPARTMENT_DOCUMENT_TYPE,
        vec![
            text("title", true),
            text("from", true),
            // The departments that need it, separated by commas.
            text("to", true),
            text("when", false),
            // The page or the command of the application that makes it; empty when none does.
            text("app", false),
            text("note", false),
        ],
    )]
}
