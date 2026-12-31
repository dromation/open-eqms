//! The FMEA registers of Open FMEA that hold plain records: design elements, interfaces, parameter
//! diagrams, software characteristics, requirement gaps, learning cases, review schedules and
//! the team. They share one table-driven shape (a name, some fields, an optional status), so the
//! types, the forms, the commands and the pages are all made from `REGISTERS`.
//!
//! The field names follow the records of `open_fmea.html`, so that the shared container (JSON)
//! carries them across to Open FMEA and Open PPAP unchanged.

use open_eqms_object_runtime::types::ObjectTypeDefinition;
use open_eqms_runtime_contracts::PropertyValueKind;

use crate::evidence_model::{choice, definition, prop, text};

/// What a field of a register holds.
#[derive(Clone, Copy, Debug)]
pub enum RegisterKind {
    Text,
    Choice(&'static [&'static str]),
    /// A number from the first to the second value.
    Number(f64, f64),
    /// A reference to a record of another register (its slug).
    Record(&'static str),
}

#[derive(Clone, Copy, Debug)]
pub struct RegisterField {
    pub name: &'static str,
    pub label: &'static str,
    pub kind: RegisterKind,
    pub required: bool,
}

#[derive(Debug)]
pub struct Register {
    pub slug: &'static str,
    pub type_name: &'static str,
    pub page: &'static str,
    pub title: &'static str,
    pub singular: &'static str,
    pub description: &'static str,
    /// The property that names a record, and how the form calls it.
    pub primary: &'static str,
    pub primary_label: &'static str,
    pub fields: &'static [RegisterField],
    /// The statuses of a record, the first being the one it starts with; empty when it has none.
    pub statuses: &'static [&'static str],
    /// Whether two records may not have the same name.
    pub unique: bool,
    pub new_label: &'static str,
    pub status_label: &'static str,
}

/// The button that writes over what a record says; one for every register.
pub const CORRECT_LABEL: &str = "Correct record";

const SIZE: RegisterKind = RegisterKind::Number(0.0, 1_000_000.0);

pub(crate) const fn field(
    name: &'static str,
    label: &'static str,
    kind: RegisterKind,
    required: bool,
) -> RegisterField {
    RegisterField {
        name,
        label,
        kind,
        required,
    }
}

const TEXT: RegisterKind = RegisterKind::Text;

pub const REGISTERS: [Register; 12] = [
    Register {
        slug: "design-element",
        type_name: "quality.design_element",
        page: "designelements",
        title: "Design elements",
        singular: "design element",
        description: "The parts of the product (system, subsystem, component, assembly, software) that functions, interfaces and the DFMEA speak about.",
        primary: "name",
        primary_label: "Name",
        fields: &[
            field(
                "kind",
                "Kind",
                RegisterKind::Choice(&["component", "assembly", "subsystem", "system", "software"]),
                true,
            ),
            field("source", "Source", TEXT, false),
        ],
        statuses: &["active", "retired"],
        unique: true,
        new_label: "New design element",
        status_label: "Design element status",
    },
    Register {
        slug: "interface",
        type_name: "quality.interface",
        page: "interfaces",
        title: "Interfaces",
        singular: "interface",
        description: "How two design elements meet: only interfaces recorded here are shown, none is guessed.",
        primary: "name",
        primary_label: "Name",
        fields: &[
            field("from", "From element", RegisterKind::Record("design-element"), true),
            field("to", "To element", RegisterKind::Record("design-element"), true),
            field(
                "kind",
                "Kind",
                RegisterKind::Choice(&["physical", "energy", "information", "material"]),
                true,
            ),
            field("description", "Description", TEXT, false),
        ],
        statuses: &[],
        unique: false,
        new_label: "New interface",
        status_label: "Interface status",
    },
    Register {
        slug: "p-diagram",
        type_name: "quality.parameter_diagram",
        page: "pdiagrams",
        title: "Parameter diagrams (P-Diagram)",
        singular: "parameter diagram",
        description: "For one design element: what goes in, what it controls, what disturbs it, the ideal function, the error states and the response.",
        primary: "name",
        primary_label: "Design element or title",
        fields: &[
            field("input_signals", "Input signals", TEXT, false),
            field("control_factors", "Control factors", TEXT, false),
            field("noise_factors", "Noise factors", TEXT, false),
            field("ideal_function", "Ideal function", TEXT, false),
            field("error_states", "Error states", TEXT, false),
            field("output", "Output / response", TEXT, false),
        ],
        statuses: &[],
        unique: true,
        new_label: "New parameter diagram",
        status_label: "Parameter diagram status",
    },
    Register {
        slug: "software-characteristic",
        type_name: "quality.software_characteristic",
        page: "softwarechars",
        title: "Software characteristics",
        singular: "software characteristic",
        description: "What the software must be, with its target and how it is verified (the software side of the characteristics).",
        primary: "name",
        primary_label: "Name",
        fields: &[
            field(
                "category",
                "Category",
                RegisterKind::Choice(&[
                    "usability",
                    "reliability",
                    "performance",
                    "security",
                    "compatibility",
                    "safety",
                    "other",
                ]),
                true,
            ),
            field("requirement", "Requirement", TEXT, true),
            field("target", "Target", TEXT, false),
            field("verification", "Verification", TEXT, false),
            field(
                "criticality",
                "Criticality",
                RegisterKind::Choice(&["medium", "low", "high"]),
                true,
            ),
        ],
        statuses: &["draft", "active", "verified", "retired"],
        unique: true,
        new_label: "New software characteristic",
        status_label: "Software characteristic status",
    },
    Register {
        slug: "requirement-gap",
        type_name: "quality.requirement_gap",
        page: "requirementgaps",
        title: "Requirement gaps",
        singular: "requirement gap",
        description: "Where a requirement was missing, ambiguous or untestable, the failure it could cause, and the characteristic it became.",
        primary: "text",
        primary_label: "The gap",
        fields: &[
            field("area", "Area", TEXT, false),
            field("gap_type", "Kind of gap", TEXT, false),
            field("potential_failure_mode", "Potential failure mode", TEXT, false),
            field("severity", "Severity (1-10)", RegisterKind::Number(1.0, 10.0), false),
            field(
                "linked_characteristic",
                "Became software characteristic",
                RegisterKind::Record("software-characteristic"),
                false,
            ),
            field("source", "Source", TEXT, false),
        ],
        statuses: &["open", "converted", "closed"],
        unique: false,
        new_label: "New requirement gap",
        status_label: "Requirement gap status",
    },
    Register {
        slug: "learning-case",
        type_name: "quality.learning_case",
        page: "learningcases",
        title: "Learning cases",
        singular: "learning case",
        description: "Lessons from a failure that happened: what failed, why, how it was found, what was done and what to keep.",
        primary: "title",
        primary_label: "Title",
        fields: &[
            field("domain", "Domain", TEXT, false),
            field("failure_mode", "Failure mode", TEXT, false),
            field("cause", "Cause", TEXT, false),
            field("detection", "How it was detected", TEXT, false),
            field("methods", "Methods used (comma separated)", TEXT, false),
            field("action", "Action", TEXT, false),
            field("result", "Result", TEXT, false),
            field("lessons", "Lessons (separated by ;)", TEXT, false),
        ],
        statuses: &[],
        unique: true,
        new_label: "New learning case",
        status_label: "Learning case status",
    },
    Register {
        slug: "tolerance",
        type_name: "quality.tolerance_range",
        page: "tolerances",
        title: "Tolerance tables",
        singular: "tolerance range",
        description: "General tolerances by nominal size, of any standard or your own (ISO 2768, ISO 3302-1, ISO 20457, ...): one line per size range. A requirement written as a size and a table name, e.g. 4.4 ISO 3302-1 E2, takes its limits from here. A whole table is imported from a CSV file with the columns table; over; up to; plus; minus.",
        primary: "table",
        primary_label: "Table (standard and class)",
        fields: &[
            field("over", "Over (nominal size)", SIZE, true),
            field("upto", "Up to and including", SIZE, true),
            field("plus", "Plus", SIZE, true),
            field("minus", "Minus (empty: same as plus)", SIZE, false),
        ],
        statuses: &[],
        unique: false,
        new_label: "New tolerance range",
        status_label: "Tolerance range status",
    },
    Register {
        slug: "tool-validation",
        type_name: "quality.tool_validation",
        page: "toolvalidation",
        title: "Tool validation",
        singular: "tool validation",
        description: "A tool, mould or gauge tried out inside the plant before it is used for production: why, on how many parts, what was found and whether it is released.",
        primary: "name",
        primary_label: "Tool, mould or gauge",
        fields: &[
            field("date", "Date (YYYY-MM-DD)", TEXT, true),
            field(
                "reason",
                "Why it is validated",
                RegisterKind::Choice(&["new_tool", "after_repair", "after_change", "periodic"]),
                true,
            ),
            field(
                "result",
                "Result",
                RegisterKind::Choice(&["released", "released_with_conditions", "rejected"]),
                true,
            ),
            field("product", "Product made with it", TEXT, false),
            field("checked", "Parts checked", TEXT, false),
            field("findings", "Findings and conditions", TEXT, false),
            field("approved_by", "Released by", TEXT, false),
            field("next", "Next validation (YYYY-MM-DD)", TEXT, false),
        ],
        statuses: &[],
        unique: false,
        new_label: "New tool validation",
        status_label: "Tool validation status",
    },
    Register {
        slug: "after-action-review",
        type_name: "quality.after_action_review",
        page: "aar",
        title: "After action reviews",
        singular: "after action review",
        description: "Shortly after an event: what was expected, what happened, why the two differ, what to keep and what to do differently, and who follows it up.",
        primary: "title",
        primary_label: "Event",
        fields: &[
            field("date", "Date (YYYY-MM-DD)", TEXT, true),
            field("expected", "What was expected", TEXT, true),
            field("happened", "What actually happened", TEXT, true),
            field("why", "Why the difference", TEXT, false),
            field("keep", "Keep doing", TEXT, false),
            field("change", "Do differently", TEXT, false),
            field("owner", "Followed up by", TEXT, false),
        ],
        statuses: &["open", "followed_up"],
        unique: false,
        new_label: "New after action review",
        status_label: "After action review status",
    },
    Register {
        slug: "review",
        type_name: "quality.review_schedule",
        page: "reviewschedules",
        title: "Review schedules",
        singular: "review",
        description: "The reviews that are planned (design, FMEA, validation, management, customer), when, and who holds them.",
        primary: "name",
        primary_label: "Review",
        fields: &[
            field(
                "kind",
                "Kind",
                RegisterKind::Choice(&[
                    "fmea_review",
                    "design_review",
                    "validation_review",
                    "management_review",
                    "customer_review",
                ]),
                true,
            ),
            field("due", "Due (YYYY-MM-DD)", TEXT, true),
            field("owner", "Held by", TEXT, false),
            field("subject", "About", TEXT, false),
        ],
        statuses: &["planned", "held", "cancelled"],
        unique: false,
        new_label: "New review",
        status_label: "Review status",
    },
    Register {
        slug: "team-member",
        type_name: "quality.team_member",
        page: "fmeateam",
        title: "FMEA team",
        singular: "team member",
        description: "Who takes part in the FMEA work, in which role and from which area.",
        primary: "name",
        primary_label: "Name",
        fields: &[
            field("role", "Role", TEXT, true),
            field("area", "Area", TEXT, false),
        ],
        statuses: &["active", "inactive"],
        unique: true,
        new_label: "New team member",
        status_label: "Team member status",
    },
    Register {
        slug: "fmea-project",
        type_name: "quality.fmea_project",
        page: "fmeaprojects",
        title: "FMEA projects",
        singular: "FMEA project",
        description: "The FMEA projects of Open FMEA (which analyses they hold, who owns them, how far they are).",
        primary: "name",
        primary_label: "Name",
        fields: &[
            field("types", "Analyses (DFMEA, PFMEA, ...)", TEXT, false),
            field("owner", "Owner", TEXT, false),
            field("start", "Start", TEXT, false),
            field("revision", "Revision", TEXT, false),
        ],
        statuses: &["in_progress", "planned", "completed", "on_hold"],
        unique: true,
        new_label: "New FMEA project",
        status_label: "FMEA project status",
    },
];

/// Every register: those of the FMEA and those of the rest of the menu (`registers_menu`).
pub fn all_registers() -> impl Iterator<Item = &'static Register> {
    REGISTERS
        .iter()
        .chain(crate::registers_menu::MENU_REGISTERS)
}

/// A field the program fills from other records: no form asks for it and nobody types it.
pub fn filled_by_program(slug: &str, name: &str) -> bool {
    slug == "gate-review" && name == "at_gate"
}

pub fn register_of_slug(slug: &str) -> Option<&'static Register> {
    all_registers().find(|register| register.slug == slug)
}

pub fn register_of_page(page: &str) -> Option<&'static Register> {
    all_registers().find(|register| register.page == page)
}

pub fn register_of_type(type_name: &str) -> Option<&'static Register> {
    all_registers().find(|register| register.type_name == type_name)
}

pub fn register_slugs() -> String {
    all_registers()
        .map(|register| register.slug)
        .collect::<Vec<_>>()
        .join("|")
}

/// The easy-view button a command line of a register stands for (for a page's action).
pub fn button_of_command(command: &str) -> Option<&'static str> {
    let mut words = command.split_whitespace();
    let verb = words.next()?;
    let slug = words.next()?;
    if verb == "set-record" {
        return register_of_slug(slug)
            .or_else(|| crate::correctable_model::correctable_of_slug(slug))
            .map(|_| CORRECT_LABEL);
    }
    let register = register_of_slug(slug)?;
    match verb {
        "add-record" => Some(register.new_label),
        "set-record-status" => Some(register.status_label),
        _ => None,
    }
}

pub fn register_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    all_registers()
        .map(|register| {
            let mut properties = vec![text(register.primary, true)];
            for field in register.fields {
                properties.push(match field.kind {
                    RegisterKind::Text => text(field.name, field.required),
                    RegisterKind::Choice(values) => choice(field.name, values),
                    RegisterKind::Number(..) => {
                        prop(field.name, PropertyValueKind::Number, field.required)
                    }
                    RegisterKind::Record(_) => {
                        prop(field.name, PropertyValueKind::Reference, field.required)
                    }
                });
            }
            if !register.statuses.is_empty() {
                properties.push(choice("status", register.statuses));
            }
            definition(register.type_name, properties)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_register_is_told_apart_and_its_references_exist() {
        let registers = all_registers().collect::<Vec<_>>();
        for (index, register) in registers.iter().enumerate() {
            assert!(registers[index + 1..]
                .iter()
                .all(|other| other.slug != register.slug
                    && other.page != register.page
                    && other.type_name != register.type_name));
            for field in register.fields {
                if let RegisterKind::Record(slug) = field.kind {
                    assert!(register_of_slug(slug).is_some(), "{slug}");
                }
                assert_ne!(field.name, register.primary);
                assert_ne!(field.name, "status");
            }
        }
        assert_eq!(register_object_type_definitions().len(), registers.len());
        assert_eq!(
            button_of_command("add-record interface"),
            Some("New interface")
        );
        assert_eq!(button_of_command("add-record nothing"), None);
    }
}
