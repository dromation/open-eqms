//! The registers behind the entries of the menu: projects, audits, suppliers, budgets and the
//! rest. Each is a table with a name, a few fields and statuses; the type, the form, the
//! commands and the page are made from the same line, exactly as for the FMEA registers.
//!
//! Field names `due`, `date` and `next` are checked as dates and get a calendar. A field
//! named `result` is a verdict: it has to be given, none is preselected.

use crate::chart_templates::{SOURCES, TEMPLATE_IDS};
use crate::layout_templates::LAYOUT_IDS;
use crate::method_templates::METHOD_IDS;
use crate::registers_model::{field, Register, RegisterField, RegisterKind};

const TEXT: RegisterKind = RegisterKind::Text;
const AMOUNT: RegisterKind = RegisterKind::Number(0.0, 1_000_000_000_000.0);

/// An optional text.
const fn t(name: &'static str, label: &'static str) -> RegisterField {
    field(name, label, TEXT, false)
}

/// A text that has to be given.
const fn tr(name: &'static str, label: &'static str) -> RegisterField {
    field(name, label, TEXT, true)
}

/// An optional number.
const fn n(name: &'static str, label: &'static str) -> RegisterField {
    field(name, label, AMOUNT, false)
}

/// One of these; the first is taken when nothing is said (never for `result`).
const fn ch(
    name: &'static str,
    label: &'static str,
    values: &'static [&'static str],
) -> RegisterField {
    field(name, label, RegisterKind::Choice(values), false)
}

/// A record of another register, which has to be there.
const fn of(name: &'static str, label: &'static str, slug: &'static str) -> RegisterField {
    field(name, label, RegisterKind::Record(slug), true)
}

const DUE: RegisterField = t("due", "Due (YYYY-MM-DD)");
const DATE: RegisterField = t("date", "Date (YYYY-MM-DD)");
const NEXT: RegisterField = t("next", "Next (YYYY-MM-DD)");
const OWNER: RegisterField = t("owner", "Responsible");

const LEVEL: &[&str] = &["not_rated", "low", "medium", "high"];
const WORK: &[&str] = &["open", "in_progress", "done", "cancelled"];
const REVISION: &[&str] = &["draft", "in_review", "released", "obsolete"];
const VERDICT: &[&str] = &["accepted", "accepted_with_conditions", "rejected"];
const PASS: &[&str] = &["passed", "failed"];
const OUTCOME: &[&str] = &["pending", "passed", "failed"];

macro_rules! register {
    ($slug:literal, $kind:literal, $page:literal, $title:literal, $singular:literal,
     $primary:literal, $unique:literal, $statuses:expr, $description:literal,
     [$($field:expr),* $(,)?]) => {
        Register {
            slug: $slug,
            type_name: concat!("registry.", $kind),
            page: $page,
            title: $title,
            singular: $singular,
            description: $description,
            primary: "name",
            primary_label: $primary,
            fields: &[$($field),*],
            statuses: $statuses,
            unique: $unique,
            new_label: concat!("New ", $singular),
            status_label: concat!("Status of the ", $singular),
        }
    };
}

pub const MENU_REGISTERS: &[Register] =
    &[
        // Saved views: a layout of the table of a page (`layout_templates`).
        register!(
            "view",
            "view",
            "layouts",
            "Layouts & views",
            "view",
            "Name",
            false,
            &[],
            "A page shown as cards, a sheet, a board, a summary or another layout, with a filter. A saved view is laid out anew from the records every time.",
            [
                ch("template", "Layout", &LAYOUT_IDS),
                ch("source", "Page the data is from", &SOURCES),
                t("group", "Group (a column of the page)"),
                t("second", "Second column (cross table)"),
                t("filter_column", "Filter: column"),
                t("filter_value", "Filter: the value it contains"),
                field(
                    "table",
                    "Table of the page (1 is the first)",
                    RegisterKind::Number(1.0, 20.0),
                    false
                )
            ]
        ),
        // Saved runs of the methods on the table of a page (`method_templates`).
        register!(
            "method-run",
            "method_run",
            "analyses",
            "Analyses",
            "run",
            "Name",
            false,
            &[],
            "A method of engineering, research or market work on the table of a page, with its columns, weights and filter. A saved run is worked out anew from the records every time and names them.",
            [
                ch("method", "Method", &METHOD_IDS),
                ch("source", "Page the data is from", &SOURCES),
                t("value", "Number worked on (a column)"),
                t("group", "Groups or categories (a column)"),
                t("second", "Second number (correlation)"),
                t("weights", "Criteria and weights (Cost:-2, Quality:3)"),
                t("filter_column", "Filter: column"),
                t("filter_value", "Filter: the value it contains"),
                field(
                    "table",
                    "Table of the page (1 is the first)",
                    RegisterKind::Number(1.0, 20.0),
                    false
                )
            ]
        ),
        // Which records belong to which part (`part_scope`).
        register!(
            "part-link",
            "part_link",
            "partscope",
            "Part scope",
            "part link",
            "Link",
            false,
            &[],
            "Which records belong to which part, so that the documents of a part hold only its records.",
            [
                t("part", "Part (PPAP part id or part number)"),
                t("record", "Record id"),
                t("note", "Note")
            ]
        ),
        // Charts and diagrams drawn from the pages (`chart_templates`).
        register!(
            "chart",
            "chart",
            "charts",
            "Charts & diagrams",
            "chart",
            "Name",
            false,
            &[],
            "Charts and diagrams from a template and the table of any page. A saved one is drawn anew from the records every time.",
            [
                ch("template", "Template", &TEMPLATE_IDS),
                ch("source", "Page the data is from", &SOURCES),
                t("by", "Group (a column of the page)"),
                t("value", "Value (a column of numbers)"),
                t("second", "Second column"),
                field(
                    "table",
                    "Table of the page (1 is the first)",
                    RegisterKind::Number(1.0, 20.0),
                    false
                )
            ]
        ),
        // Projects and tasks.
        register!(
            "project",
            "project",
            "projects",
            "Projects & tasks",
            "project",
            "Project",
            true,
            &["planned", "active", "on_hold", "completed", "cancelled"],
            "The projects, who leads each and by when.",
            [
                t("goal", "Goal"),
                OWNER,
                t("start", "Start (YYYY-MM-DD)"),
                DUE,
                ch("priority", "Priority", LEVEL)
            ]
        ),
        register!(
            "project-member",
            "project_member",
            "projectteam",
            "Project team & responsibilities",
            "project member",
            "Person",
            false,
            &[],
            "Who is in which project, in what role and answering for what.",
            [
                of("project", "Project", "project"),
                t("role", "Role"),
                t("department", "Department"),
                t("responsibility", "Responsible for")
            ]
        ),
        register!(
            "program",
            "program",
            "portfolio",
            "Portfolio & programs",
            "program",
            "Name",
            true,
            &["proposed", "active", "completed", "cancelled"],
            "Programs and portfolios that group projects towards one objective.",
            [
                ch("kind", "Kind", &["program", "portfolio"]),
                t("objective", "Objective"),
                OWNER,
                t("projects", "Projects in it")
            ]
        ),
        register!(
            "milestone",
            "milestone",
            "projectplanning",
            "WBS, schedule & milestones",
            "milestone",
            "Work package or milestone",
            false,
            WORK,
            "The work breakdown of a project with its dates and what each part waits for.",
            [
                of("project", "Project", "project"),
                t("code", "WBS code"),
                t("start", "Start (YYYY-MM-DD)"),
                DUE,
                OWNER,
                t("depends", "Waits for")
            ]
        ),
        register!(
            "project-resource",
            "project_resource",
            "projectresources",
            "Resources, budget & capacity",
            "project resource",
            "Resource",
            false,
            &[],
            "People, equipment, material and money a project has planned and used.",
            [
                of("project", "Project", "project"),
                ch(
                    "kind",
                    "Kind",
                    &["people", "equipment", "material", "money"]
                ),
                n("budgeted", "Planned"),
                n("used", "Used"),
                t("unit", "Unit")
            ]
        ),
        register!(
            "raid-item",
            "raid_item",
            "projectrisks",
            "RAID & project changes",
            "RAID item",
            "What",
            false,
            &["open", "mitigating", "closed"],
            "Risks, assumptions, issues, dependencies and changes of the projects.",
            [
                of("project", "Project", "project"),
                ch(
                    "kind",
                    "Kind",
                    &["risk", "assumption", "issue", "dependency", "change"]
                ),
                ch("severity", "Severity", LEVEL),
                OWNER,
                DUE,
                t("response", "Response")
            ]
        ),
        // Research.
        register!(
            "research-topic",
            "research_topic",
            "research",
            "Research & technology roadmap",
            "research topic",
            "Topic",
            true,
            &["idea", "active", "paused", "done", "dropped"],
            "What is being researched, how far ahead and why.",
            [
                ch("horizon", "Horizon", &["near", "mid", "far"]),
                t("objective", "Objective"),
                t("technology", "Technology"),
                OWNER,
                DUE
            ]
        ),
        register!(
            "hypothesis",
            "hypothesis",
            "hypotheses",
            "Hypotheses & experiments",
            "hypothesis",
            "Hypothesis",
            false,
            &[
                "proposed",
                "testing",
                "supported",
                "refuted",
                "inconclusive"
            ],
            "What is believed, the experiment that would show it wrong and what was seen.",
            [
                t("experiment", "Experiment"),
                t("expected", "Expected"),
                t("observed", "Observed"),
                OWNER,
                DUE
            ]
        ),
        // Development and design.
        register!(
            "product-development",
            "product_development",
            "development",
            "Product development",
            "product development",
            "Product",
            true,
            &["active", "on_hold", "released", "stopped"],
            "The products being developed and the stage each has reached.",
            [
                ch(
                    "stage",
                    "Stage",
                    &[
                        "concept",
                        "design",
                        "prototype",
                        "verification",
                        "validation",
                        "production"
                    ]
                ),
                t("customer", "Customer"),
                OWNER,
                DUE
            ]
        ),
        register!(
            "concept-review",
            "concept_review",
            "concepts",
            "Concept reviews",
            "concept review",
            "Concept",
            false,
            &[],
            "The reviews of concepts and what was decided at each.",
            [
                DATE,
                field("result", "Decision", RegisterKind::Choice(VERDICT), true),
                t("participants", "Participants"),
                t("findings", "Findings"),
                t("follow_up", "Next step")
            ]
        ),
        register!(
            "dfma-study",
            "dfma_study",
            "dfma",
            "DFMA overview",
            "DFMA study",
            "Part or assembly",
            false,
            WORK,
            "Studies of design for manufacture and assembly and what each saves.",
            [t("finding", "Finding"), t("saving", "Saving"), OWNER, DUE]
        ),
        register!(
            "dfa-study",
            "dfa_study",
            "dfa",
            "Design for Assembly",
            "DFA study",
            "Assembly",
            false,
            WORK,
            "How an assembly can be put together with fewer parts and easier motions.",
            [
                n("parts", "Number of parts"),
                t("handling", "Handling difficulty"),
                t("insertion", "Insertion difficulty"),
                t("proposal", "Proposal"),
                OWNER
            ]
        ),
        register!(
            "dfm-study",
            "dfm_study",
            "dfm",
            "Design for Manufacturing",
            "DFM study",
            "Part",
            false,
            WORK,
            "What of a design the process cannot make well and what is proposed.",
            [
                t("process", "Process"),
                t("constraint", "Constraint"),
                t("proposal", "Proposal"),
                OWNER,
                DUE
            ]
        ),
        register!("development-check", "development_check", "developmentcontrols",
        "Verification & validation", "development check", "Check", false, &[],
        "Verification and validation of a development: the method, what passes and the outcome.",
        [ch("kind", "Kind", &["verification", "validation"]), t("item", "Item"),
         t("method", "Method"), t("acceptance", "Acceptance criterion"), DATE,
         ch("outcome", "Outcome", OUTCOME)]),
        register!(
            "apqp-item",
            "apqp_item",
            "apqp",
            "APQP & launch",
            "APQP deliverable",
            "Deliverable",
            false,
            &["open", "in_progress", "done", "not_required"],
            "The deliverables of advanced product quality planning, phase by phase, to the launch.",
            [
                ch(
                    "phase",
                    "Phase",
                    &[
                        "1_planning",
                        "2_product",
                        "3_process",
                        "4_validation",
                        "5_launch"
                    ]
                ),
                t("part", "Part"),
                OWNER,
                DUE
            ]
        ),
        // Engineering.
        register!(
            "configuration",
            "configuration",
            "bom",
            "BOM, specifications & configuration",
            "configuration item",
            "Item",
            false,
            REVISION,
            "The specifications, BOMs and software of an item with the revision that is valid.",
            [
                ch(
                    "kind",
                    "Kind",
                    &["specification", "bom", "software", "configuration"]
                ),
                t("revision", "Revision"),
                DATE,
                OWNER
            ]
        ),
        register!(
            "engineering-change",
            "engineering_change",
            "engineeringchanges",
            "Engineering changes & release",
            "engineering change",
            "Change",
            false,
            &[
                "requested",
                "assessed",
                "approved",
                "rejected",
                "implemented",
                "verified"
            ],
            "Changes from the request through assessment, approval and implementation.",
            [
                t("part", "Part"),
                t("reason", "Reason"),
                t("impact", "Impact"),
                t("requested_by", "Requested by"),
                OWNER,
                DUE,
                ch(
                    "customer_approval",
                    "Customer approval",
                    &["not_needed", "needed", "approved"]
                )
            ]
        ),
        register!(
            "tooling",
            "tooling",
            "industrialization",
            "Industrialization & tooling",
            "tooling item",
            "Tool",
            false,
            &["planned", "ordered", "in_trial", "approved", "in_use", "retired"],
            "Tools, moulds, gauges and fixtures from the order to their use.",
            [
                ch(
                    "kind",
                    "Kind",
                    &["tool", "mould", "jig", "gauge", "fixture"]
                ),
                t("part", "Part"),
                t("supplier", "Supplier"),
                DUE,
                n("cost", "Cost")
            ]
        ),
        // Process management.
        register!(
            "business-process",
            "business_process",
            "processes",
            "Process architecture & ownership",
            "business process",
            "Process",
            true,
            &[],
            "The processes of the organisation and who owns each.",
            [
                ch("kind", "Kind", &["core", "support", "management"]),
                OWNER,
                t("inputs", "Inputs"),
                t("outputs", "Outputs"),
                t("indicator", "Indicator")
            ]
        ),
        register!(
            "process-map",
            "process_map",
            "processmapping",
            "SIPOC, BPMN & Turtle diagrams",
            "process map",
            "Map",
            false,
            REVISION,
            "Suppliers, inputs, outputs, customers, resources and methods of a process.",
            [
                ch("kind", "Kind", &["sipoc", "turtle", "bpmn"]),
                of("process", "Process", "business-process"),
                t("suppliers", "Suppliers"),
                t("inputs", "Inputs"),
                t("outputs", "Outputs"),
                t("customers", "Customers"),
                t("resources", "Resources"),
                t("methods", "Methods")
            ]
        ),
        register!(
            "standard-work",
            "standard_work",
            "standardwork",
            "Standard work & process performance",
            "standard work",
            "Operation",
            false,
            &[],
            "Takt, cycle and stock of the standard work of an operation.",
            [
                t("process", "Process"),
                n("takt", "Takt time (s)"),
                n("cycle", "Cycle time (s)"),
                n("wip", "Standard stock"),
                t("revision", "Revision")
            ]
        ),
        register!(
            "process-improvement",
            "process_improvement",
            "processimprovement",
            "VSM, Lean & process improvement",
            "process improvement",
            "Improvement",
            false,
            WORK,
            "Value stream and lean work on a process: now, wanted, who and by when.",
            [
                ch("method", "Method", &["vsm", "lean", "5s", "smed", "other"]),
                t("process", "Process"),
                t("current", "Current state"),
                t("target", "Target state"),
                OWNER,
                DUE
            ]
        ),
        // Production and maintenance.
        register!("material", "material", "materialbom", "Materials & recipes", "material",
        "Material", true, &[],
        "Raw materials, mixtures and semi-finished goods with the recipe of those that have one.",
        [t("code", "Code"),
         ch("kind", "Kind", &["raw", "mixture", "semi_finished", "finished", "auxiliary"]),
         t("unit", "Unit"), t("recipe", "Recipe"), t("supplier", "Supplier")]),
        register!(
            "resource-requirement",
            "resource_requirement",
            "productionresources",
            "Resource requirements",
            "resource requirement",
            "Resource",
            false,
            &[],
            "What making a product takes: machines, people, tools and material.",
            [
                t("product", "Product"),
                ch("kind", "Kind", &["machine", "people", "tool", "material"]),
                n("quantity", "Quantity"),
                t("unit", "Unit"),
                n("time", "Time per piece (s)")
            ]
        ),
        register!(
            "spare-part",
            "spare_part",
            "servicebom",
            "Service BOM & spares",
            "spare part",
            "Spare part",
            false,
            &[],
            "The spare parts of the machines with the stock on hand and the least to keep.",
            [
                t("machine", "Machine"),
                t("part_number", "Part number"),
                n("on_hand", "On hand"),
                n("minimum", "Least to keep"),
                t("supplier", "Supplier")
            ]
        ),
        // Plant management.
        register!(
            "plant",
            "plant",
            "plants",
            "Plant selection & profiles",
            "plant",
            "Plant",
            true,
            &["planned", "operating", "closed"],
            "The plants, where they are and what they make.",
            [
                t("code", "Code"),
                t("country", "Country"),
                t("kind", "Kind"),
                t("products", "Products")
            ]
        ),
        register!(
            "work-center",
            "work_center",
            "plantstructure",
            "Areas, lines, cells & work centers",
            "work center",
            "Name",
            false,
            &[],
            "The structure of a plant: areas, lines, cells and work centers.",
            [
                ch("kind", "Kind", &["area", "line", "cell", "work_center"]),
                of("plant", "Plant", "plant"),
                t("parent", "Part of"),
                OWNER
            ]
        ),
        register!(
            "capacity-plan",
            "capacity_plan",
            "plantplanning",
            "Layout, capacity & commissioning",
            "capacity plan",
            "Line or area",
            false,
            WORK,
            "Layout, capacity against demand and the commissioning of lines.",
            [
                of("plant", "Plant", "plant"),
                ch("kind", "Kind", &["capacity", "layout", "commissioning"]),
                n("capacity", "Capacity"),
                n("demand", "Demand"),
                t("unit", "Unit"),
                DUE
            ]
        ),
        register!(
            "facility",
            "facility",
            "facilities",
            "Facilities, utilities & energy",
            "facility",
            "Facility",
            false,
            &[],
            "Buildings, utilities and energy with what they consume.",
            [
                ch(
                    "kind",
                    "Kind",
                    &["building", "utility", "energy", "compressed_air", "water"]
                ),
                t("location", "Location"),
                n("consumption", "Consumption"),
                t("unit", "Unit"),
                OWNER
            ]
        ),
        register!(
            "plant-structure-item",
            "plant_structure_item",
            "plantbom",
            "Plant structure & asset BOM",
            "plant structure item",
            "Asset",
            false,
            &[],
            "What each part of a plant consists of.",
            [
                t("parent", "Part of"),
                n("quantity", "Quantity"),
                t("unit", "Unit"),
                t("note", "Note")
            ]
        ),
        register!(
            "equipment-item",
            "equipment_item",
            "equipmentbom",
            "Equipment & machine BOM",
            "equipment BOM item",
            "Component",
            false,
            &[],
            "The components of a machine or a piece of equipment.",
            [
                t("parent", "Of machine"),
                n("quantity", "Quantity"),
                t("unit", "Unit"),
                t("note", "Note")
            ]
        ),
        register!(
            "tooling-item",
            "tooling_item",
            "toolingbom",
            "Tools, fixtures & work resources",
            "tooling BOM item",
            "Component",
            false,
            &[],
            "What a tool, a fixture or a work resource consists of.",
            [
                t("parent", "Of tool"),
                n("quantity", "Quantity"),
                t("unit", "Unit"),
                t("note", "Note")
            ]
        ),
        register!(
            "material-link",
            "material_link",
            "plantmaterial",
            "Plant material & logistics links",
            "material link",
            "Material",
            false,
            &[],
            "Where material comes from, where it goes and by what.",
            [
                t("source", "From"),
                t("destination", "To"),
                t("means", "Moved by"),
                t("note", "Note")
            ]
        ),
        // Quality and compliance.
        register!(
            "audit",
            "audit",
            "audits",
            "Audits & findings",
            "audit",
            "Audit",
            false,
            &["planned", "done", "closed"],
            "System, process, product, supplier and layered audits with what they found.",
            [
                ch(
                    "kind",
                    "Kind",
                    &["process", "system", "product", "supplier", "layered", "external"]
                ),
                DATE,
                t("auditor", "Auditor"),
                t("area", "Area"),
                n("majors", "Major findings"),
                n("minors", "Minor findings"),
                t("findings", "Findings"),
                OWNER
            ]
        ),
        register!(
            "nonconformity",
            "nonconformity",
            "nonconformities",
            "Nonconformities & disposition",
            "nonconformity",
            "Nonconformity",
            false,
            &["open", "contained", "closed"],
            "What does not conform, where it was found and what becomes of it.",
            [
                DATE,
                t("part", "Part"),
                n("quantity", "Quantity"),
                ch(
                    "found",
                    "Found at",
                    &["process", "incoming", "final", "customer", "audit"]
                ),
                ch(
                    "disposition",
                    "Disposition",
                    &["undecided", "rework", "scrap", "use_as_is", "return"]
                ),
                t("approved_by", "Approved by"),
                OWNER
            ]
        ),
        register!(
            "capa",
            "capa",
            "capa",
            "CAPA & effectiveness",
            "CAPA",
            "Problem",
            false,
            &["open", "implemented", "verified", "closed"],
            "Corrective and preventive actions and whether they did what they were for.",
            [
                ch("kind", "Kind", &["corrective", "preventive"]),
                t("source", "Source"),
                t("root_cause", "Root cause"),
                t("action", "Action"),
                OWNER,
                DUE,
                ch(
                    "effectiveness",
                    "Effectiveness",
                    &["not_checked", "effective", "not_effective"]
                )
            ]
        ),
        register!(
            "validation-plan",
            "validation_plan",
            "validationplans",
            "Validation plans & protocols",
            "validation plan",
            "Plan",
            false,
            &["draft", "approved", "executed"],
            "What will be validated, how far and what has to be met.",
            [
                t("product", "Product"),
                t("scope", "Scope"),
                t("acceptance", "Acceptance"),
                OWNER,
                DUE
            ]
        ),
        register!(
            "test-plan",
            "test_plan",
            "testplans",
            "Test plans, methods & acceptance criteria",
            "test plan",
            "Test",
            false,
            REVISION,
            "Test methods with their standard, sample size and acceptance criterion.",
            [
                t("method", "Method"),
                t("standard", "Standard"),
                t("acceptance", "Acceptance criterion"),
                n("sample", "Sample size"),
                t("equipment", "Equipment")
            ]
        ),
        register!(
            "verification-record",
            "verification_record",
            "verificationplans",
            "Verification plans & records",
            "verification record",
            "Verification",
            false,
            &[],
            "Requirements verified, by which method and with what outcome.",
            [
                t("item", "Item"),
                t("requirement", "Requirement"),
                t("method", "Method"),
                DATE,
                ch("outcome", "Outcome", OUTCOME)
            ]
        ),
        // Documents and the quality management system.
        register!(
            "document",
            "document",
            "documents",
            "Documents",
            "controlled document",
            "Title",
            false,
            REVISION,
            "The documents of the organisation, which revision holds and where it is.",
            [
                t("code", "Code"),
                ch(
                    "kind",
                    "Kind",
                    &[
                        "procedure",
                        "instruction",
                        "form",
                        "specification",
                        "drawing",
                        "record",
                        "policy",
                        "manual"
                    ]
                ),
                t("revision", "Revision"),
                OWNER,
                t("location", "Location"),
                t("process", "QMS process")
            ]
        ),
        register!(
            "quality-policy",
            "quality_policy",
            "qms",
            "QMS policies, objectives & scope",
            "QMS statement",
            "Statement",
            false,
            REVISION,
            "The quality policy, the objectives and the scope of the management system.",
            [
                ch("kind", "Kind", &["policy", "objective", "scope"]),
                t("target", "Target"),
                OWNER,
                NEXT
            ]
        ),
        register!(
            "document-revision",
            "document_revision",
            "qmsdocuments",
            "Document control & revisions",
            "document revision",
            "Change",
            false,
            &[],
            "What changed in each revision of a document, when and by whom.",
            [
                of("document", "Document", "document"),
                t("revision", "Revision"),
                DATE,
                t("author", "Author"),
                t("reason", "Reason")
            ]
        ),
        register!(
            "approval",
            "approval",
            "qmsapprovals",
            "Review, approval & publication",
            "approval",
            "Step",
            false,
            &[],
            "Reviews, approvals and publications of documents.",
            [
                of("document", "Document", "document"),
                ch("step", "Step", &["review", "approval", "publication"]),
                t("person", "Person"),
                DATE,
                ch("outcome", "Outcome", &["pending", "approved", "rejected"])
            ]
        ),
        register!(
            "record-retention",
            "record_retention",
            "qmsrecords",
            "Records, retention & distribution",
            "retention rule",
            "Record",
            true,
            &[],
            "How long each kind of record is kept, where and who gets it.",
            [
                n("years", "Years to keep"),
                t("location", "Location"),
                t("distribution", "Goes to"),
                t("disposal", "Disposal")
            ]
        ),
        register!(
            "qms-process",
            "qms_process",
            "qmssystem",
            "QMS processes & responsibilities",
            "QMS process",
            "Process",
            true,
            &[],
            "The processes of the management system with the clause, the owner and the indicator.",
            [
                t("clause", "Clause of the standard"),
                OWNER,
                t("inputs", "Inputs"),
                t("outputs", "Outputs"),
                t("indicator", "Indicator")
            ]
        ),
        register!(
            "compliance-requirement",
            "compliance_requirement",
            "compliance",
            "Requirements & compliance evidence",
            "compliance requirement",
            "Requirement",
            false,
            &["to_assess", "compliant", "gap", "not_applicable"],
            "Requirements of laws, standards and customers and the evidence that they are met.",
            [
                ch(
                    "source",
                    "Source",
                    &["law", "standard", "customer", "internal"]
                ),
                t("reference", "Reference"),
                t("evidence", "Evidence"),
                OWNER,
                DUE
            ]
        ),
        register!(
            "qualification",
            "qualification",
            "qualification",
            "Qualification & validation planning",
            "qualification",
            "Subject",
            false,
            WORK,
            "Qualification of equipment, processes, people and suppliers.",
            [
                ch(
                    "kind",
                    "Kind",
                    &["equipment", "process", "person", "supplier"]
                ),
                ch("stage", "Stage", &["dq", "iq", "oq", "pq"]),
                DATE,
                NEXT,
                ch("outcome", "Outcome", OUTCOME)
            ]
        ),
        // People and competence.
        register!(
            "employee",
            "employee",
            "people",
            "Employees & organization",
            "employee",
            "Name",
            false,
            &["active", "away", "left"],
            "The people, their department and position.",
            [
                t("code", "Number"),
                t("department", "Department"),
                t("position", "Position"),
                t("shift", "Shift")
            ]
        ),
        register!(
            "role",
            "role",
            "roles",
            "Roles & responsibilities",
            "role",
            "Role",
            true,
            &[],
            "What each role answers for, what it may decide and who stands in.",
            [
                t("department", "Department"),
                t("responsibilities", "Responsibilities"),
                t("authority", "Authority"),
                t("deputy", "Deputy")
            ]
        ),
        register!(
            "onboarding",
            "onboarding",
            "onboarding",
            "Recruitment, onboarding & offboarding",
            "onboarding case",
            "Person",
            false,
            WORK,
            "Recruiting, introducing and seeing off people, with the checklist of each.",
            [
                ch(
                    "kind",
                    "Kind",
                    &["onboarding", "recruitment", "offboarding"]
                ),
                DATE,
                OWNER,
                t("checklist", "Checklist")
            ]
        ),
        register!(
            "skill",
            "skill",
            "skillsmatrix",
            "Employee skills matrix",
            "skill rating",
            "Person",
            false,
            &[],
            "Who can do what: 0 not at all, 1 knows of it, 2 with help, 3 alone, 4 teaches it.",
            [
                tr("skill", "Skill"),
                field("level", "Level (0-4)", RegisterKind::Number(0.0, 4.0), true),
                DATE
            ]
        ),
        register!(
            "training-need",
            "training_need",
            "trainingneeds",
            "Training needs & effectiveness",
            "training need",
            "Person",
            false,
            &["open", "planned", "done"],
            "What a person still has to learn, why, and whether the training worked.",
            [
                tr("skill", "Skill"),
                t("reason", "Reason"),
                DUE,
                ch(
                    "effectiveness",
                    "Effectiveness",
                    &["not_checked", "effective", "not_effective"]
                )
            ]
        ),
        register!(
            "knowledge-transfer",
            "knowledge_transfer",
            "knowledgetransfer",
            "Knowledge transfer & succession",
            "knowledge transfer",
            "Knowledge",
            false,
            WORK,
            "Knowledge that only one person holds and who takes it over.",
            [t("holder", "Held by"), t("successor", "Taken over by"), DUE]
        ),
        register!(
            "learning-path",
            "learning_path",
            "education",
            "Learning paths",
            "learning path",
            "Path",
            true,
            &[],
            "The courses that make up the way into a role.",
            [
                t("role", "For the role"),
                t("courses", "Courses"),
                n("hours", "Hours")
            ]
        ),
        register!(
            "course",
            "course",
            "courses",
            "Courses & sessions",
            "course",
            "Course",
            false,
            &["planned", "done", "cancelled"],
            "Courses and their sessions with the trainer and who takes part.",
            [
                DATE,
                t("trainer", "Trainer"),
                t("provider", "Provider"),
                n("hours", "Hours"),
                t("participants", "Participants")
            ]
        ),
        register!(
            "practical-training",
            "practical_training",
            "practicaltraining",
            "Practice & mentoring",
            "practical training",
            "Person",
            false,
            WORK,
            "Practice at the workplace with a mentor.",
            [t("mentor", "Mentor"), t("task", "Task"), DATE, DUE]
        ),
        register!(
            "certification",
            "certification",
            "certifications",
            "Assessments & renewal",
            "certification",
            "Person",
            false,
            &[],
            "Assessments of people, their result and when they have to be renewed.",
            [
                tr("skill", "What was assessed"),
                DATE,
                field("result", "Result", RegisterKind::Choice(PASS), true),
                NEXT
            ]
        ),
        // Health, safety and environment.
        register!(
            "safety-event",
            "safety_event",
            "safety",
            "Hazards, incidents & near misses",
            "safety event",
            "What happened",
            false,
            &["open", "in_progress", "closed"],
            "Hazards, near misses, incidents and accidents and what was done about them.",
            [
                ch(
                    "kind",
                    "Kind",
                    &["hazard", "near_miss", "incident", "accident"]
                ),
                DATE,
                t("area", "Area"),
                ch("severity", "Severity", LEVEL),
                OWNER,
                t("measure", "Measure")
            ]
        ),
        register!(
            "safety-measure",
            "safety_measure",
            "safetyprevention",
            "Prevention & safety measures",
            "safety measure",
            "Measure",
            false,
            &["planned", "done", "verified"],
            "Measures against hazards, in the order of how well they protect.",
            [
                t("hazard", "Hazard"),
                ch(
                    "kind",
                    "Kind",
                    &[
                        "engineering",
                        "elimination",
                        "substitution",
                        "administrative",
                        "ppe"
                    ]
                ),
                t("area", "Area"),
                OWNER,
                DUE
            ]
        ),
        register!(
            "environmental-aspect",
            "environmental_aspect",
            "environment",
            "Environmental aspects & objectives",
            "environmental aspect",
            "Aspect",
            false,
            &[],
            "What of the work touches the environment, how much and what is aimed at.",
            [
                t("activity", "Activity"),
                t("impact", "Impact"),
                ch("significance", "Significance", LEVEL),
                t("objective", "Objective"),
                OWNER
            ]
        ),
        register!(
            "emergency-scenario",
            "emergency_scenario",
            "emergencies",
            "Emergency preparedness & continuity",
            "emergency scenario",
            "Scenario",
            true,
            &[],
            "What could stop the work or harm people and how it is answered.",
            [
                ch(
                    "kind",
                    "Kind",
                    &["fire", "spill", "power", "it", "weather", "medical", "supply"]
                ),
                t("response", "Response"),
                t("contacts", "Contacts"),
                OWNER,
                NEXT
            ]
        ),
        register!(
            "emergency-drill",
            "emergency_drill",
            "emergencyplans",
            "Emergency plans, drills & contacts",
            "emergency drill",
            "Drill",
            false,
            &[],
            "Drills of the emergency plans and how they went.",
            [
                of("scenario", "Scenario", "emergency-scenario"),
                DATE,
                t("participants", "Participants"),
                ch("outcome", "Outcome", OUTCOME),
                t("findings", "Findings"),
                NEXT
            ]
        ),
        // Data, sensors and automation.
        register!(
            "dataset",
            "dataset",
            "datacatalog",
            "Data catalogue & ownership",
            "dataset",
            "Dataset",
            true,
            &[],
            "The data the organisation keeps, who owns it and how sensitive it is.",
            [
                OWNER,
                t("source", "Source"),
                ch(
                    "classification",
                    "Classification",
                    &["internal", "public", "confidential", "personal"]
                ),
                t("retention", "Kept for"),
                t("description", "Description")
            ]
        ),
        register!(
            "master-data",
            "master_data",
            "masterdata",
            "Master data & semantic mapping",
            "master data mapping",
            "Term",
            false,
            &[],
            "What a key or a term is called in each system.",
            [
                ch(
                    "domain",
                    "Domain",
                    &["part", "customer", "supplier", "machine", "other"]
                ),
                t("system", "System"),
                t("key", "Key there"),
                t("meaning", "Meaning")
            ]
        ),
        register!(
            "data-quality-check",
            "data_quality_check",
            "dataquality",
            "Data quality, lineage & retention",
            "data quality check",
            "Rule",
            false,
            &[],
            "Rules the data has to keep and how the last check went.",
            [
                of("dataset", "Dataset", "dataset"),
                DATE,
                ch("outcome", "Outcome", OUTCOME),
                t("lineage", "Comes from")
            ]
        ),
        register!(
            "data-source",
            "data_source",
            "dataintegration",
            "Sources, ingestion & interfaces",
            "data source",
            "Source",
            true,
            &[],
            "Files, databases, interfaces and machines data comes in from.",
            [
                ch(
                    "kind",
                    "Kind",
                    &["file", "database", "api", "machine", "sensor"]
                ),
                ch("direction", "Direction", &["in", "out", "both"]),
                t("frequency", "How often"),
                OWNER
            ]
        ),
        register!(
            "sensor",
            "sensor",
            "sensors",
            "Sensor registry & measurement chains",
            "sensor",
            "Sensor",
            true,
            &["in_use", "spare", "faulty", "retired"],
            "The sensors, what they measure, where they are and when they are calibrated.",
            [
                ch(
                    "kind",
                    "Kind",
                    &[
                        "temperature",
                        "pressure",
                        "vibration",
                        "dimension",
                        "force",
                        "current",
                        "camera",
                        "other"
                    ]
                ),
                t("unit", "Unit"),
                t("location", "Location"),
                t("machine", "Machine"),
                NEXT
            ]
        ),
        register!(
            "sensing-guideline",
            "sensing_guideline",
            "sensorguidelines",
            "Sensing & acquisition guidelines",
            "sensing guideline",
            "Characteristic",
            false,
            &[],
            "How a characteristic is to be sensed: method, rate and accuracy.",
            [
                t("method", "Method"),
                t("rate", "Sampling rate"),
                t("accuracy", "Accuracy"),
                t("note", "Note")
            ]
        ),
        register!(
            "signal",
            "signal",
            "telemetry",
            "Telemetry, events & signal quality",
            "signal",
            "Signal",
            false,
            &[],
            "The signals that come in and how far they can be trusted.",
            [
                of("sensor", "Sensor", "sensor"),
                ch("quality", "Quality", &["good", "uncertain", "bad"]),
                t("frequency", "How often"),
                t("description", "Description")
            ]
        ),
        register!(
            "automation-scope",
            "automation_scope",
            "automation",
            "Automation scope & readiness",
            "automation candidate",
            "Process",
            false,
            &["candidate", "planned", "automated"],
            "What could be automated, how it is done now and how ready it is (0-5).",
            [
                ch("current", "Now", &["manual", "partly", "automated"]),
                t("target", "Wanted"),
                field(
                    "readiness",
                    "Readiness (0-5)",
                    RegisterKind::Number(0.0, 5.0),
                    false
                ),
                OWNER
            ]
        ),
        register!(
            "automation-workflow",
            "automation_workflow",
            "automationflows",
            "End-to-end automation workflows",
            "automation workflow",
            "Workflow",
            true,
            &["idea", "designed", "tested", "live", "stopped"],
            "Workflows from the trigger to the end, across systems.",
            [
                t("trigger", "Starts with"),
                t("steps", "Steps"),
                t("systems", "Systems"),
                OWNER
            ]
        ),
        register!(
            "automation-exception",
            "automation_exception",
            "automationexceptions",
            "Exceptions, fallback & recovery",
            "automation exception",
            "Exception",
            false,
            &[],
            "What can go wrong in a workflow, what happens then and how it recovers.",
            [
                of("workflow", "Workflow", "automation-workflow"),
                t("condition", "When"),
                t("fallback", "Fallback"),
                t("recovery", "Recovery"),
                OWNER
            ]
        ),
        // Digital twins and the AI pilot. The AI itself stays outside: these are records.
        register!(
            "digital-twin",
            "digital_twin",
            "twins",
            "Twin registry & physical links",
            "digital twin",
            "Twin",
            true,
            &["planned", "active", "retired"],
            "Models of physical things and the data that keeps them true.",
            [
                ch("kind", "Kind", &["product", "process", "machine", "plant"]),
                t("physical", "Physical counterpart"),
                t("data_source", "Data source"),
                OWNER
            ]
        ),
        register!(
            "twin-model",
            "twin_model",
            "twinmodels",
            "Model versions & validation",
            "twin model version",
            "Version",
            false,
            &[],
            "The versions of a twin's model and how each was validated.",
            [
                of("twin", "Twin", "digital-twin"),
                t("method", "Method"),
                DATE,
                ch("outcome", "Validation", OUTCOME),
                t("limits", "Known limits")
            ]
        ),
        register!(
            "twin-scenario",
            "twin_scenario",
            "twinscenarios",
            "Simulation & what-if scenarios",
            "twin scenario",
            "Scenario",
            false,
            &["draft", "run", "reviewed"],
            "What if: the assumption, what the model expects and what was seen.",
            [
                of("twin", "Twin", "digital-twin"),
                t("assumption", "Assumption"),
                t("expected", "Expected (simulated)"),
                t("observed", "Observed")
            ]
        ),
        register!(
            "ai-data-set",
            "ai_data_set",
            "aidata",
            "Data readiness & authorized context",
            "AI data permission",
            "Data",
            false,
            &["requested", "authorized", "withdrawn"],
            "Which data an external AI may be given, for what and with what limits.",
            [
                t("purpose", "Purpose"),
                t("authorized_by", "Authorized by"),
                ch(
                    "classification",
                    "Classification",
                    &["internal", "public", "confidential", "personal"]
                ),
                t("restrictions", "Restrictions")
            ]
        ),
        register!(
            "ai-scenario",
            "ai_scenario",
            "aiscenarios",
            "Twin scenarios & alternatives",
            "alternative",
            "Alternative",
            false,
            &["proposed", "chosen", "rejected"],
            "Alternatives weighed against each other, with benefit and risk.",
            [
                t("scenario", "Scenario"),
                t("benefit", "Benefit"),
                t("risk", "Risk"),
                OWNER
            ]
        ),
        register!(
            "ai-draft",
            "ai_draft",
            "aidocuments",
            "QMS drafts & document assistance",
            "AI draft",
            "Document",
            false,
            &["draft", "reviewed", "accepted", "rejected"],
            "Drafts an AI helped with: nothing holds before a person has reviewed it.",
            [
                t("kind", "Kind"),
                t("requested_by", "Requested by"),
                t("reviewed_by", "Reviewed by"),
                DATE
            ]
        ),
        register!(
            "ai-proposal",
            "ai_proposal",
            "aiactions",
            "Proposals, approvals & follow-up",
            "AI proposal",
            "Proposal",
            false,
            &["proposed", "approved", "rejected", "done"],
            "What an AI proposed, who decided and what came of it.",
            [
                t("command", "Command"),
                t("proposed_by", "Proposed by"),
                t("decided_by", "Decided by"),
                DATE,
                t("effect", "Effect")
            ]
        ),
        // What was written and said: mail brought in from files, and notes.
        register!(
            "communication",
            "communication",
            "communications",
            "Communications (mail & notes)",
            "communication",
            "Message",
            true,
            &[],
            "Messages and notes with the day they were written, who wrote, and the records they name.",
            [
                ch("kind", "Kind", &["email", "document", "note", "call"]),
                DATE,
                t("time", "Time (UTC, HH:MM)"),
                t("from", "From"),
                t("to", "To"),
                t("about", "About (records named)"),
                t("attachments", "Attachments"),
                t("excerpt", "Excerpt"),
                t("msgid", "Message-ID"),
                t("inreply", "In reply to (Message-ID)")
            ]
        ),
        // Sales and the value chain.
        register!(
            "prospect",
            "prospect",
            "prospects",
            "Prospects (potential customers)",
            "prospect",
            "Company",
            true,
            &[
                "new",
                "contacted",
                "interested",
                "qualified",
                "not_interested",
                "converted"
            ],
            "Companies that may become customers: who they are, how they were found and what comes next.",
            [
                t("country", "Country"),
                t("contact", "Contact"),
                ch(
                    "source",
                    "Source",
                    &[
                        "referral",
                        "fair",
                        "website",
                        "outreach",
                        "existing_customer",
                        "other"
                    ]
                ),
                t("industry", "Industry"),
                t("interest", "Interested in"),
                t("step", "Next step"),
                t("next", "Next contact (YYYY-MM-DD)"),
                OWNER
            ]
        ),
        register!(
            "lead",
            "lead",
            "sales",
            "Leads & opportunities",
            "lead",
            "Opportunity",
            false,
            &["new", "qualified", "offered", "won", "lost"],
            "Possible business: for whom, how much and who follows it.",
            [t("customer", "Customer"), n("value", "Value"), OWNER, DUE]
        ),
        register!(
            "quotation",
            "quotation",
            "quotations",
            "RFQ, feasibility & quotations",
            "quotation",
            "Request for quotation",
            false,
            &["received", "feasibility", "quoted", "won", "lost"],
            "Requests for quotation, whether they can be done and what was offered.",
            [
                t("customer", "Customer"),
                t("product", "Product"),
                n("quantity", "Quantity"),
                n("price", "Price"),
                ch(
                    "feasibility",
                    "Feasibility",
                    &["not_assessed", "feasible", "with_changes", "not_feasible"]
                ),
                DUE
            ]
        ),
        register!(
            "contract-review",
            "contract_review",
            "contracts",
            "Contract review & order handover",
            "contract review",
            "Contract",
            false,
            &["open", "accepted", "handed_over", "rejected"],
            "What a contract asks for and what of it is a risk, before it is accepted.",
            [
                t("customer", "Customer"),
                t("reference", "Reference"),
                t("requirements", "Requirements"),
                t("risks", "Risks"),
                DATE,
                OWNER
            ]
        ),
        register!(
            "service-case",
            "service_case",
            "service",
            "After-sales, warranty & service",
            "service case",
            "Case",
            false,
            &["open", "in_progress", "closed"],
            "Warranty, service and returns after the delivery.",
            [
                t("customer", "Customer"),
                t("product", "Product"),
                ch("kind", "Kind", &["warranty", "service", "repair", "return"]),
                DATE,
                n("cost", "Cost"),
                OWNER
            ]
        ),
        register!(
            "supplier",
            "supplier",
            "suppliers",
            "Suppliers",
            "supplier",
            "Supplier",
            true,
            &["candidate", "approved", "conditional", "blocked"],
            "The suppliers with their rating, delivery quality and certificate.",
            [
                t("code", "Code"),
                t("country", "Country"),
                t("contact", "Contact"),
                ch("rating", "Rating", &["not_rated", "a", "b", "c"]),
                n("ppm", "PPM"),
                n("late", "Late deliveries"),
                t("certificate", "Certificate"),
                NEXT
            ]
        ),
        register!(
            "sourcing",
            "sourcing",
            "supplychain",
            "Supply network & sourcing",
            "sourcing line",
            "Material",
            false,
            &[],
            "Which supplier delivers a material, how long it takes and whether there is another.",
            [
                of("supplier", "Supplier", "supplier"),
                n("lead_time", "Lead time (days)"),
                ch("single_source", "Only source", &["no", "yes"]),
                t("note", "Note")
            ]
        ),
        register!(
            "demand-forecast",
            "demand_forecast",
            "demandplanning",
            "Demand, S&OP & supply planning",
            "demand plan line",
            "Product",
            false,
            &[],
            "Demand planned for a period and what came.",
            [
                tr("period", "Period"),
                n("forecast", "Planned demand"),
                n("actual", "Actual demand"),
                OWNER
            ]
        ),
        register!(
            "purchase-order",
            "purchase_order",
            "procurement",
            "Procurement & supplier development",
            "purchase order",
            "Order number",
            false,
            &["requested", "ordered", "received", "cancelled"],
            "What was ordered from whom and when it is due.",
            [
                of("supplier", "Supplier", "supplier"),
                t("material", "Material"),
                n("quantity", "Quantity"),
                n("price", "Price"),
                DUE
            ]
        ),
        register!(
            "supply-risk",
            "supply_risk",
            "supplyrisk",
            "Supply continuity & risk",
            "supply risk",
            "Risk",
            false,
            &["open", "mitigating", "closed"],
            "What could stop supply and what is done against it.",
            [
                of("supplier", "Supplier", "supplier"),
                ch("severity", "Severity", LEVEL),
                t("measure", "Measure"),
                OWNER
            ]
        ),
        register!(
            "storage-location",
            "storage_location",
            "logistics",
            "Warehousing & internal logistics",
            "storage location",
            "Location",
            true,
            &[],
            "Where things are stored and how full each place is.",
            [
                ch("kind", "Kind", &["warehouse", "area", "rack", "line_side"]),
                n("capacity", "Capacity"),
                n("used", "Used"),
                t("unit", "Unit")
            ]
        ),
        register!(
            "packing-item",
            "packing_item",
            "logisticsbom",
            "Packaging, kits & logistics BOM",
            "kit item",
            "Item",
            false,
            &[],
            "What a kit or a packed unit consists of.",
            [
                t("parent", "Of kit"),
                n("quantity", "Quantity"),
                t("unit", "Unit"),
                t("note", "Note")
            ]
        ),
        register!(
            "packaging-spec",
            "packaging_spec",
            "packaging",
            "Packaging & handling",
            "packaging specification",
            "Product",
            false,
            REVISION,
            "How a product is packed and handled.",
            [
                t("container", "Container"),
                n("quantity", "Pieces per container"),
                t("material", "Material"),
                ch("returnable", "Returnable", &["no", "yes"]),
                t("handling", "Handling")
            ]
        ),
        register!(
            "return",
            "goods_return",
            "reverselogistics",
            "Returns & reverse logistics",
            "return of goods",
            "Return",
            false,
            &["announced", "received", "processed"],
            "Goods that come back, why and what becomes of them.",
            [
                t("customer", "Customer"),
                t("product", "Product"),
                n("quantity", "Quantity"),
                t("reason", "Reason"),
                DATE,
                ch(
                    "disposition",
                    "Disposition",
                    &["undecided", "restock", "rework", "scrap"]
                )
            ]
        ),
        register!(
            "shipment",
            "shipment",
            "transport",
            "Shipments, routes & carriers",
            "shipment",
            "Shipment",
            false,
            &["planned", "loaded", "delivered", "problem"],
            "Shipments with their carrier and route.",
            [
                t("carrier", "Carrier"),
                t("route", "Route"),
                DATE,
                t("delivery_note", "Delivery note"),
                n("packages", "Packages")
            ]
        ),
        register!(
            "transport-condition",
            "transport_condition",
            "coldchain",
            "Transport conditions & cold chain",
            "transport reading",
            "Reading",
            false,
            &[],
            "Conditions measured on the way against the limits allowed.",
            [
                of("shipment", "Shipment", "shipment"),
                field(
                    "lower",
                    "Lowest allowed",
                    RegisterKind::Number(-1000.0, 1000.0),
                    false
                ),
                field(
                    "upper",
                    "Highest allowed",
                    RegisterKind::Number(-1000.0, 1000.0),
                    false
                ),
                field(
                    "measured",
                    "Measured",
                    RegisterKind::Number(-1000.0, 1000.0),
                    true
                ),
                t("unit", "Unit")
            ]
        ),
        // Finance and cost.
        register!(
            "budget",
            "budget",
            "budgets",
            "Budgets & forecasts",
            "budget line",
            "Line",
            false,
            &[],
            "Money planned or forecast for a period and what was spent.",
            [
                tr("period", "Period"),
                ch("kind", "Kind", &["budget", "forecast"]),
                t("area", "Area"),
                n("budgeted", "Planned"),
                n("actual", "Actual")
            ]
        ),
        register!(
            "investor",
            "investor",
            "investors",
            "Investors & funding",
            "investor",
            "Investor",
            true,
            &[
                "identified",
                "contacted",
                "interested",
                "in_review",
                "committed",
                "declined"
            ],
            "Who may put money into the business, in which round, how much is asked and what comes next.",
            [
                ch(
                    "kind",
                    "Kind",
                    &[
                        "business_angel",
                        "venture_fund",
                        "bank",
                        "grant",
                        "strategic",
                        "other"
                    ]
                ),
                t("contact", "Contact"),
                t("round", "Round"),
                n("amount", "Amount asked"),
                n("committed", "Amount committed"),
                t("step", "Next step"),
                t("next", "Next contact (YYYY-MM-DD)"),
                OWNER
            ]
        ),
        register!(
            "investment",
            "investment",
            "investments",
            "Investments & asset value",
            "investment",
            "Investment",
            false,
            &["proposed", "approved", "in_progress", "done", "rejected"],
            "Investments with their amount and what each is to save a year.",
            [
                n("amount", "Amount"),
                n("saving", "Saving a year"),
                OWNER,
                DUE
            ]
        ),
        register!(
            "cost-entry",
            "cost_entry",
            "costs",
            "Cost management",
            "cost entry",
            "Cost",
            false,
            &[],
            "Costs by kind: of failures inside and outside, of appraisal and of prevention.",
            [
                DATE,
                ch(
                    "category",
                    "Category",
                    &[
                        "other",
                        "internal_failure",
                        "external_failure",
                        "appraisal",
                        "prevention"
                    ]
                ),
                field("amount", "Amount", AMOUNT, true),
                t("area", "Area"),
                t("reference", "Reference")
            ]
        ),
        register!(
            "cost-model",
            "cost_model",
            "costmodels",
            "Product & process costing",
            "cost model",
            "Product",
            false,
            &[],
            "What one piece costs: material, work, machine and overheads.",
            [
                n("material", "Material"),
                n("labour", "Work"),
                n("machine", "Machine"),
                n("overhead", "Overheads"),
                n("price", "Price")
            ]
        ),
        register!(
            "cost-variance",
            "cost_variance",
            "costreduction",
            "Variances & cost reduction",
            "cost variance",
            "Variance",
            false,
            WORK,
            "Where more is spent than the standard says and what is done about it.",
            [
                t("area", "Area"),
                n("standard", "Standard"),
                n("actual", "Actual"),
                t("action", "Action"),
                OWNER
            ]
        ),
        // Improvement.
        register!(
            "improvement",
            "improvement",
            "improvement",
            "Improvement portfolio & lessons learned",
            "improvement",
            "Improvement",
            false,
            &["proposed", "in_progress", "done", "rejected"],
            "Ideas, lessons and improvement projects with their benefit.",
            [
                ch("kind", "Kind", &["idea", "lesson", "project"]),
                t("benefit", "Benefit"),
                OWNER,
                DUE
            ]
        ),
        register!(
            "pdca",
            "pdca",
            "pdca",
            "PDCA & Kaizen",
            "PDCA cycle",
            "Problem",
            false,
            &["open", "closed"],
            "Plan, do, check, act: one cycle for one problem.",
            [
                ch("phase", "Phase", &["plan", "do", "check", "act"]),
                t("target", "Target"),
                t("outcome", "Outcome"),
                OWNER,
                DUE
            ]
        ),
        register!(
            "a3",
            "a3",
            "a3",
            "A3 problem solving",
            "A3 report",
            "Problem",
            false,
            &["open", "closed"],
            "One sheet: background, now, wanted, why, what against it and the follow-up.",
            [
                t("background", "Background"),
                t("current", "Current condition"),
                t("target", "Target condition"),
                t("analysis", "Analysis"),
                t("countermeasures", "Countermeasures"),
                t("follow_up", "Follow-up"),
                OWNER
            ]
        ),
        register!(
            "dmaic",
            "dmaic",
            "dmaic",
            "DMAIC & Six Sigma",
            "DMAIC project",
            "Problem",
            false,
            &["open", "closed"],
            "Define, measure, analyse, improve, control, with the metric from and to.",
            [
                ch(
                    "phase",
                    "Phase",
                    &["define", "measure", "analyse", "improve", "control"]
                ),
                t("metric", "Metric"),
                n("baseline", "Baseline"),
                n("target", "Target"),
                OWNER
            ]
        ),
        register!(
            "experiment",
            "experiment",
            "doe",
            "Design of Experiments",
            "experiment",
            "Experiment",
            false,
            &["planned", "run", "evaluated"],
            "Planned experiments: factors, levels, runs and what was found.",
            [
                t("factors", "Factors"),
                t("levels", "Levels"),
                n("runs", "Runs"),
                t("response", "Response"),
                t("finding", "Finding"),
                OWNER
            ]
        ),
        register!(
            "method",
            "method",
            "methods",
            "Methodology catalogue & relationships",
            "method",
            "Method",
            true,
            &[],
            "The methods in use, when each is the right one and what it takes and gives.",
            [
                t("family", "Family"),
                t("use_when", "Use when"),
                t("inputs", "Inputs"),
                t("outputs", "Outputs")
            ]
        ),
        // Enterprise and content.
        register!(
            "legal-entity",
            "legal_entity",
            "enterprise",
            "Group, entities & operating model",
            "entity",
            "Entity",
            true,
            &[],
            "The group, its companies, plants and departments and how they hang together.",
            [
                ch("kind", "Kind", &["company", "group", "plant", "department"]),
                t("parent", "Part of"),
                t("country", "Country"),
                t("model", "Operating model")
            ]
        ),
        register!(
            "objective",
            "objective",
            "enterprisestrategy",
            "Strategy, objectives & portfolio",
            "objective",
            "Objective",
            false,
            &["open", "achieved", "dropped"],
            "Objectives by perspective with the target, where it stands and who answers.",
            [
                ch(
                    "perspective",
                    "Perspective",
                    &["process", "financial", "customer", "people"]
                ),
                t("target", "Target"),
                t("current", "Current"),
                OWNER,
                DUE
            ]
        ),
        register!(
            "governance-policy",
            "governance_policy",
            "enterprisegovernance",
            "Governance, policies & delegation",
            "governance policy",
            "Policy",
            true,
            REVISION,
            "Policies, delegations and rules with who owns and who approves them.",
            [
                ch("kind", "Kind", &["policy", "delegation", "rule"]),
                OWNER,
                t("approver", "Approver"),
                NEXT
            ]
        ),
        register!(
            "template",
            "template",
            "enterprisecontent",
            "Shared templates & method libraries",
            "template",
            "Template",
            true,
            REVISION,
            "Templates, methods and libraries shared between sites.",
            [
                ch("kind", "Kind", &["template", "method", "library"]),
                t("revision", "Revision"),
                OWNER,
                t("location", "Location")
            ]
        ),
        register!(
            "content-release",
            "content_release",
            "contentrelease",
            "Content revisions & rollout",
            "content release",
            "Content",
            false,
            &["draft", "released", "rolled_out"],
            "Which revision of shared content went to which sites, and when.",
            [t("revision", "Revision"), DATE, t("sites", "Sites"), OWNER]
        ),
        register!(
            "department",
            "department",
            "administration",
            "Administration",
            "department",
            "Department",
            true,
            &[],
            "The departments with their code and manager.",
            [
                t("code", "Code"),
                t("manager", "Manager"),
                t("site", "Site")
            ]
        ),
    ];
