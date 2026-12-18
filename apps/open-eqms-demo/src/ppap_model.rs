//! Production Part Approval Process (PPAP) after the owner's Open PPAP HTML application, so that
//! the desktop application and Open PPAP hold the same things: a part, its submissions at a
//! level from 1 to 5, and for each submission the 18 elements with what the level asks of each
//! (submit to the customer, retain at the supplier, defined by the customer), the document that
//! answers it and the result of the submission. The requirement of each element at each level is
//! the one of the PPAP manual as Open PPAP has it. Like `catalog_model`, the types are what a
//! Content Package would supply; no part is built in.

use crate::evidence_model::{choice, definition, prop, text};
use open_eqms_object_runtime::types::ObjectTypeDefinition;
use open_eqms_runtime_contracts::PropertyValueKind;

pub const PART_TYPE: &str = "ppap.part";
pub const SUBMISSION_TYPE: &str = "ppap.submission";
pub const ELEMENT_TYPE: &str = "ppap.element";

pub const LEVELS: [&str; 5] = ["1", "2", "3", "4", "5"];
pub const RESULTS: [&str; 3] = ["approved", "rejected", "interim"];
pub const STATUSES: [&str; 4] = ["submit", "retain", "customer", "not_applicable"];
pub const INCLUDE: [&str; 2] = ["yes", "no"];

/// The reasons for a submission, as Open PPAP lists them.
pub const REASONS: [&str; 10] = [
    "Initial submission",
    "Engineering change(s)",
    "Tooling: transfer, replacement, refurbishment or additional",
    "Correction of discrepancy",
    "Tooling inactive > 1 year",
    "Change to optional construction or material",
    "Sub-supplier or material source change",
    "Change in part processing",
    "Parts produced at additional location",
    "Other",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Requirement {
    Submit,
    Retain,
    Customer,
    NotApplicable,
}

impl Requirement {
    pub fn value(self) -> &'static str {
        match self {
            Requirement::Submit => "submit",
            Requirement::Retain => "retain",
            Requirement::Customer => "customer",
            Requirement::NotApplicable => "not_applicable",
        }
    }
}

pub struct Element {
    pub number: u8,
    pub key: &'static str,
    pub name: &'static str,
    /// What each level from 1 to 5 asks.
    pub levels: [Requirement; 5],
}

use Requirement::{Customer, Retain, Submit};

pub const ELEMENTS: [Element; 18] = [
    Element {
        number: 1,
        key: "design_records",
        name: "Design Records",
        levels: [Retain, Retain, Submit, Customer, Submit],
    },
    Element {
        number: 2,
        key: "engineering_change_documents",
        name: "Engineering Change Documents",
        levels: [Retain, Retain, Submit, Customer, Submit],
    },
    Element {
        number: 3,
        key: "customer_engineering_approval",
        name: "Customer Engineering Approval",
        levels: [Retain, Retain, Submit, Customer, Submit],
    },
    Element {
        number: 4,
        key: "dfmea",
        name: "Design FMEA (DFMEA)",
        levels: [Retain, Retain, Submit, Customer, Submit],
    },
    Element {
        number: 5,
        key: "process_flow_diagram",
        name: "Process Flow Diagram",
        levels: [Retain, Retain, Submit, Customer, Submit],
    },
    Element {
        number: 6,
        key: "pfmea",
        name: "Process FMEA (PFMEA)",
        levels: [Retain, Retain, Submit, Customer, Submit],
    },
    Element {
        number: 7,
        key: "control_plan",
        name: "Control Plan",
        levels: [Retain, Retain, Submit, Customer, Submit],
    },
    Element {
        number: 8,
        key: "msa",
        name: "Measurement System Analysis (MSA) Studies",
        levels: [Retain, Retain, Submit, Customer, Submit],
    },
    Element {
        number: 9,
        key: "dimensional_results",
        name: "Dimensional Results",
        levels: [Retain, Submit, Submit, Customer, Submit],
    },
    Element {
        number: 10,
        key: "material_performance_test_results",
        name: "Records of Material / Performance Test Results",
        levels: [Retain, Submit, Submit, Customer, Submit],
    },
    Element {
        number: 11,
        key: "initial_process_studies",
        name: "Initial Process Studies",
        levels: [Retain, Retain, Submit, Customer, Submit],
    },
    Element {
        number: 12,
        key: "qualified_laboratory_documentation",
        name: "Qualified Laboratory Documentation",
        levels: [Retain, Submit, Submit, Customer, Submit],
    },
    Element {
        number: 13,
        key: "aar",
        name: "Appearance Approval Report (AAR)",
        levels: [Submit, Submit, Submit, Customer, Submit],
    },
    Element {
        number: 14,
        key: "sample_production_parts",
        name: "Sample Production Parts",
        levels: [Retain, Retain, Retain, Customer, Submit],
    },
    Element {
        number: 15,
        key: "master_sample",
        name: "Master Sample",
        levels: [Retain, Retain, Retain, Customer, Retain],
    },
    Element {
        number: 16,
        key: "checking_aids",
        name: "Checking Aids",
        levels: [Retain, Retain, Retain, Customer, Retain],
    },
    Element {
        number: 17,
        key: "customer_specific_requirements",
        name: "Records of Compliance with Customer-Specific Requirements",
        levels: [Retain, Retain, Submit, Customer, Submit],
    },
    Element {
        number: 18,
        key: "psw",
        name: "Part Submission Warrant (PSW)",
        levels: [Submit, Submit, Submit, Submit, Submit],
    },
];

pub fn element(key: &str) -> Option<&'static Element> {
    ELEMENTS.iter().find(|element| element.key == key)
}

/// What a level asks of an element; `level` is "1" to "5".
pub fn requirement_at(element: &Element, level: &str) -> Requirement {
    level
        .parse::<usize>()
        .ok()
        .and_then(|level| element.levels.get(level.wrapping_sub(1)).copied())
        .unwrap_or(Retain)
}

pub fn status_name(status: &str) -> &'static str {
    match status {
        "submit" => "Submit to customer",
        "retain" => "Retain at supplier",
        "customer" => "Customer-defined",
        _ => "Not applicable",
    }
}

pub fn ppap_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![
        definition(
            PART_TYPE,
            vec![
                text("part_number", true),
                text("part_name", true),
                text("customer", false),
                text("supplier_name", false),
                text("supplier_code", false),
            ],
        ),
        definition(
            SUBMISSION_TYPE,
            vec![
                prop("part", PropertyValueKind::Reference, true),
                choice("level", &LEVELS),
                text("revision", true),
                text("reason", true),
                choice("result", &RESULTS),
                text("notes", false),
            ],
        ),
        definition(
            ELEMENT_TYPE,
            vec![
                prop("submission", PropertyValueKind::Reference, true),
                // The key of the element, one of the 18.
                text("element", true),
                choice("status", &STATUSES),
                choice("include", &INCLUDE),
                // The document that answers the element: a file name or an address.
                text("file", false),
                text("notes", false),
            ],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_eighteen_elements_follow_the_levels_of_the_manual() {
        assert_eq!(ELEMENTS.len(), 18);
        assert!(ELEMENTS
            .iter()
            .enumerate()
            .all(|(index, element)| usize::from(element.number) == index + 1));
        let psw = element("psw").unwrap();
        // The warrant is submitted at every level.
        assert!((1..=5).all(|level| requirement_at(psw, &level.to_string()) == Submit));
        let design = element("design_records").unwrap();
        assert_eq!(requirement_at(design, "1"), Retain);
        assert_eq!(requirement_at(design, "3"), Submit);
        assert_eq!(requirement_at(design, "4"), Customer);
        assert_eq!(requirement_at(design, "9"), Retain);
        assert!(element("nothing").is_none());
    }
}
