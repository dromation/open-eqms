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

/// The answers of a Kano question; `neutral` is taken when nothing is said.
const KANO: &[&str] = &["neutral", "like", "expect", "tolerate", "dislike"];

/// How much a failure matters; what is not said counts as high.
const STAKE: &[&str] = &["high", "medium", "low"];
/// `no` is taken when nothing is said.
const YES_NO: &[&str] = &["no", "yes"];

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
const GATE: &[&str] = &["go", "go_with_conditions", "no_go"];
/// How far a document may travel (PRS-000 Section 53.4); nothing is classified until a person
/// says so.
const CLASSIFICATION: &[&str] = &[
    "not_classified",
    "public",
    "external",
    "nda_protected",
    "internal",
    "confidential",
    "trade_secret",
    "restricted_ip",
    "personal_data",
];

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
        // The folder the project keeps all its files in: the newest record is the one in use.
        register!(
            "project-folder",
            "project_folder",
            "projectfolder",
            "Project folder",
            "project folder",
            "Name",
            false,
            &[],
            "The folder of this computer where everything the project makes is saved: the documents, the PPAP files, the reports and the files of the programs (CAD, spreadsheets and others, each in a subfolder of its kind). The newest record is the one in use; an older one stays as the history of where the project was kept.",
            [
                t("path", "Project folder (full path of the folder)"),
                t("note", "Note (optional)")
            ]
        ),
        // What was learned from a claim (`lessons`): the parts of a lesson the claim does not
        // hold (PRS-000, Appendix B.4).
        register!(
            "lesson",
            "lesson",
            "lessons",
            "Lessons learned",
            "lesson",
            "Title",
            false,
            &["draft", "actions_in_progress", "verified", "closed", "obsolete"],
            "What was learned from a claim: the escape point, the containment, the horizontal deployment, the updated documents and the check that it worked. The causes and actions are taken from the claim.",
            [
                t("claim", "Claim it comes from (its id)"),
                ch("source", "Written by", &["person", "ai-suggestion"]),
                t("escape", "Escape point (why it was not detected)"),
                t("containment", "Containment and its removal"),
                t("horizontal", "Horizontal deployment (lines and products checked)"),
                t("documents", "Updated documents (PFMEA, control plan, instructions)"),
                t("effectiveness", "Effectiveness check (result and date)"),
                t("applicability", "Where the lesson applies")
            ]
        ),
        // What the organization knows (`knowhow`, PRS-000 Sections 16 to 18).
        register!(
            "know-how",
            "know_how",
            "knowhow",
            "Know-how",
            "know-how record",
            "Know-how",
            false,
            &[
                "observation",
                "hypothesis",
                "evidence",
                "confirmed_cause",
                "verified_action",
                "lesson_learned",
                "reusable",
                "under_review",
                "superseded"
            ],
            "What the organization knows: the problem, its cause, the action, the evidence, where it applies, who is responsible and the skill it takes.",
            [
                t("problem", "Problem"),
                t("cause", "Cause and mechanism"),
                t("action", "Action"),
                t("evidence", "Evidence"),
                t("applicability", "Where it applies"),
                t("source_record", "Came from (id of a lesson or claim)"),
                t("skill", "Skill it takes (as in the skills matrix)"),
                t("authority", "Responsible"),
                t("confirmed", "Confirmed on (YYYY-MM-DD)"),
                t("review", "Review by (YYYY-MM-DD)"),
                t("impact", "Business effect (savings, scrap avoided)"),
                ch("source", "Written by", &["person", "ai-suggestion"]),
                n("replacement_hours", "Hours it would take to work out again"),
                ch(
                    "ip",
                    "Intellectual property",
                    &["not_assessed", "not_relevant", "to_protect"]
                )
            ]
        ),
        register!(
            "know-how-reuse",
            "know_how_reuse",
            "knowhowreuse",
            "Reuse of know-how",
            "reuse of know-how",
            "Where it was used again",
            false,
            &[],
            "Each time a know-how was used again, and whether it worked.",
            [
                of("knowhow", "Know-how", "know-how"),
                DATE,
                ch(
                    "outcome",
                    "Outcome",
                    &["not_checked", "worked", "did_not_work"]
                ),
                n("saving", "Saving shown by this use (your currency)"),
                t("saving_evidence", "Evidence of the saving")
            ]
        ),
        // Investigating a problem (`problemsolving`, PRS-000 Section 20, Appendix B.5).
        register!(
            "problem",
            "problem",
            "problemsolving",
            "Problem solving",
            "problem",
            "Problem",
            false,
            &[
                "open",
                "contained",
                "analysing",
                "cause_confirmed",
                "action",
                "verification",
                "closed"
            ],
            "A problem worked through a method: its steps, the possible causes, the evidence for and against them and what has to be reviewed afterwards.",
            [
                ch(
                    "method",
                    "Method",
                    &[
                        "8d",
                        "pdca",
                        "dmaic",
                        "a3",
                        "five_why",
                        "ishikawa",
                        "is_is_not",
                        "5w2h",
                        "capa",
                        "incident",
                        "supplier",
                        "maintenance"
                    ]
                ),
                t("symptom", "What is seen"),
                t("product", "Product"),
                t("line", "Line"),
                t("work_order", "Work order"),
                t("date", "Seen on (YYYY-MM-DD)"),
                OWNER,
                t("failure_mode", "FMEA failure mode (id)"),
                t("failure_cause", "FMEA cause (id)"),
                ch("effective", "Action effective", &["not_checked", "yes", "no"]),
                t("checked_on", "Effectiveness checked on (YYYY-MM-DD)"),
                ch("fmea_review", "FMEA reviewed", &["open", "done", "not_needed"]),
                ch(
                    "control_plan_review",
                    "Control plan reviewed",
                    &["open", "done", "not_needed"]
                ),
                ch(
                    "instruction_review",
                    "Instructions and maintenance reviewed",
                    &["open", "done", "not_needed"]
                )
            ]
        ),
        register!(
            "problem-entry",
            "problem_entry",
            "problementries",
            "Problem steps",
            "step entry",
            "Step (as named on the problem)",
            false,
            &[],
            "What was found or done in a step of a problem.",
            [
                of("problem", "Problem", "problem"),
                t("content", "What was found or done"),
                DATE,
                ch("source", "Written by", &["person", "ai-suggestion"])
            ]
        ),
        register!(
            "problem-hypothesis",
            "problem_hypothesis",
            "problemhypotheses",
            "Possible causes",
            "possible cause",
            "Possible cause",
            false,
            &["open", "supported", "refuted", "confirmed"],
            "A possible cause of a problem and how it is tested.",
            [
                of("problem", "Problem", "problem"),
                t("test", "How it is tested"),
                ch("source", "Written by", &["person", "ai-suggestion"])
            ]
        ),
        register!(
            "problem-evidence",
            "problem_evidence",
            "problemevidence",
            "Problem evidence",
            "piece of evidence",
            "Evidence",
            false,
            &[],
            "What a person accepted as evidence of a problem, and for or against which cause.",
            [
                of("problem", "Problem", "problem"),
                t("record", "Record (id)"),
                ch("bearing", "Bearing", &["supports", "refutes", "context"]),
                t("hypothesis", "Possible cause (id)"),
                DATE
            ]
        ),
        // Programs of this computer (CAD, spreadsheet, ...), started from the page `software`.
        register!(
            "software",
            "software",
            "software",
            "Software",
            "software program",
            "Name",
            false,
            &[],
            "A program you already have (CAD, a spreadsheet, a calculation, electronics or any other), started from here with a shortcut; on Windows its window is placed beside this one, so that the documentation and the program are open side by side. Open-EQMS only starts it; the paths are those of this computer.",
            [
                ch("kind", "Kind (decides the subfolder of the project folder)", &crate::programs::KINDS),
                t("path", "Program file (the full path of the program)"),
                t("opens", "Opens a file by default (optional full path)"),
                ch("dock", "Place beside this window (Windows)", &["yes", "no"])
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
        // What was decided at a stage gate, with the break-even of that day (PRS-000 Section
        // 49.2).
        register!(
            "gate-review",
            "gate_review",
            "stagegates",
            "Stage gates",
            "gate review",
            "Product",
            false,
            &[],
            "What was decided at each gate of a product, and what the cost model said on that day.",
            [
                ch(
                    "gate",
                    "Gate",
                    &[
                        "concept",
                        "design",
                        "prototype",
                        "verification",
                        "validation",
                        "production"
                    ]
                ),
                DATE,
                field("result", "Decision", RegisterKind::Choice(GATE), true),
                t("participants", "Participants"),
                t("conditions", "Conditions and next step"),
                field(
                    "costmodel",
                    "Cost model the decision was taken on",
                    RegisterKind::Record("cost-model"),
                    false
                ),
                t("at_gate", "Break-even at the gate")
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
        // The uncertainty of a measurement, one component a record (PRS-000 Section 44.4).
        register!(
            "uncertainty-component",
            "uncertainty_component",
            "uncertainty",
            "Measurement uncertainty",
            "uncertainty component",
            "Component",
            false,
            &[],
            "The components of the uncertainty of a measurement and what they make together.",
            [
                tr("budget", "Measurement (what is measured and with what)"),
                ch(
                    "given",
                    "Value is given as",
                    &[
                        "standard",
                        "certificate",
                        "rectangular",
                        "triangular",
                        "u_shaped",
                        "resolution",
                        "repeatability",
                        "reproducibility"
                    ]
                ),
                n("value", "Value (empty when a study gives it)"),
                t("study", "Study it comes from (MSA page)"),
                n("k", "Coverage factor on the certificate"),
                n("readings", "Readings averaged in a result"),
                n("sensitivity", "Sensitivity coefficient"),
                t("unit", "Unit"),
                n("tolerance", "Tolerance width of what is measured"),
                t("source", "Source (certificate, study, date)")
            ]
        ),
        // A single sampling plan and what it lets through (PRS-000 Section 44.4).
        register!(
            "sampling-plan",
            "sampling_plan",
            "acceptancesampling",
            "Acceptance sampling",
            "sampling plan",
            "Inspected",
            false,
            &[],
            "How many pieces are inspected and how many may be defective, and what that lets through.",
            [
                n("lot", "Lot size (empty for a running process)"),
                field("sample", "Pieces taken", AMOUNT, true),
                n("accept", "Accept with at most this many defective (empty: none)"),
                n("aql", "Good quality, % defective"),
                n("ltpd", "Poor quality, % defective"),
                t("source", "Agreed with, or reference")
            ]
        ),
        // Process validation in its three stages (PRS-000 Section 40.5).
        register!(
            "validated-process",
            "validated_process",
            "processvalidation",
            "Process validation",
            "process",
            "Process",
            false,
            &["design", "qualification", "verification", "retired"],
            "Each process being validated, from what is critical in it to what its values say in routine production.",
            [
                t("product", "Product"),
                t("protocol", "Protocol or reference"),
                n("batches", "Qualification batches in a row (empty: 3)"),
                n("cpk", "Least Cpk (empty: 1.33)"),
                OWNER
            ]
        ),
        register!(
            "process-parameter",
            "process_parameter",
            "processparameters",
            "Critical attributes & parameters",
            "critical item",
            "Attribute or parameter",
            false,
            &[],
            "What is critical in a process, and the characteristic whose recorded values show it.",
            [
                of("process", "Process", "validated-process"),
                ch("kind", "Kind", &["quality_attribute", "process_parameter"]),
                t("characteristic", "Characteristic measured (name or id)"),
                t("why", "Why it is critical")
            ]
        ),
        register!(
            "qualification-batch",
            "qualification_batch",
            "qualificationbatches",
            "Qualification batches",
            "qualification batch",
            "Batch or lot",
            false,
            &[],
            "The batches run to qualify a process, and how each came out.",
            [
                of("process", "Process", "validated-process"),
                DATE,
                ch("outcome", "Outcome", OUTCOME),
                t("report", "Report")
            ]
        ),
        // Computerized systems and the evidence of their assurance (PRS-000 Section 40.1).
        register!(
            "computerized-system",
            "computerized_system",
            "systemvalidation",
            "Computerized system validation",
            "system",
            "System",
            false,
            &["concept", "project", "operation", "retired"],
            "Each digital system that touches a regulated process, its risk, and the evidence it has.",
            [
                ch(
                    "kind",
                    "Kind",
                    &[
                        "application",
                        "spreadsheet",
                        "data_capture",
                        "laboratory_system",
                        "infrastructure",
                        "cloud_service"
                    ]
                ),
                t("version", "Version in use"),
                t("purpose", "What it is used for"),
                ch("risk", "Impact on product quality and safety", LEVEL),
                ch("electronic_records", "Holds electronic records", &["no", "yes"]),
                ch("electronic_signatures", "Electronic signatures", &["no", "yes"]),
                ch("ai", "AI inside", &["none", "static_model", "generative_or_learning"]),
                OWNER,
                t("next", "Next periodic review (YYYY-MM-DD)")
            ]
        ),
        register!(
            "system-assurance",
            "system_assurance",
            "systemassurance",
            "System assurance records",
            "assurance record",
            "What was done or changed",
            false,
            &[],
            "What was tested or checked on a computerized system, with what result and evidence, and its changes.",
            [
                of("system", "System", "computerized-system"),
                ch(
                    "activity",
                    "Activity",
                    &[
                        "requirements",
                        "risk_assessment",
                        "supplier_assessment",
                        "scripted_testing",
                        "unscripted_testing",
                        "audit_trail_and_access",
                        "restore_test",
                        "signature_check",
                        "release_approval",
                        "periodic_review",
                        "change"
                    ]
                ),
                DATE,
                ch("outcome", "Outcome", OUTCOME),
                t("version", "Version tested"),
                t("evidence", "Evidence (file, report, ticket)"),
                t("by", "Done by")
            ]
        ),
        // What OEE is counted against; the stops, shifts and scrap are the shop floor's own.
        register!(
            "oee-standard",
            "oee_standard",
            "oee",
            "OEE (equipment effectiveness)",
            "shift time and cycle time",
            "Machine",
            false,
            &[],
            "Shift length, breaks and ideal cycle time of each machine, and what the shop floor records make of them.",
            [
                n("shift_minutes", "Shift length, minutes"),
                n("break_minutes", "Breaks in a shift, minutes"),
                t("product", "Product (empty: every product)"),
                n("cycle_seconds", "Ideal cycle time, seconds per piece")
            ]
        ),
        // Validation of an analytical method and of cleaning (PRS-000 Sections 40.3, 40.4).
        register!(
            "analytical-method",
            "analytical_method",
            "methodvalidation",
            "Analytical method validation",
            "analytical method",
            "Method",
            false,
            &[],
            "What each analytical method has to meet, and what its results show of it.",
            [
                t("unit", "Unit of the amounts"),
                n("r2", "Linearity: least r²"),
                n("recovery_low", "Accuracy: recovery at least, %"),
                n("recovery_high", "Accuracy: recovery at most, %"),
                n("rsd", "Repeatability: RSD at most, %"),
                n("irsd", "Intermediate precision: RSD at most, %"),
                t("source", "Protocol or reference")
            ]
        ),
        register!(
            "method-result",
            "method_result",
            "methodresults",
            "Method validation results",
            "method result",
            "Method (id or name)",
            false,
            &[],
            "The values measured to validate analytical methods, one a record.",
            [
                ch(
                    "test",
                    "Test",
                    &["linearity", "accuracy", "repeatability", "intermediate"]
                ),
                field("level", "Amount taken or added", AMOUNT, true),
                field("value", "Response (linearity) or amount found", AMOUNT, true),
                DATE,
                t("run", "Run, analyst or instrument")
            ]
        ),
        register!(
            "cleaning-limit",
            "cleaning_limit",
            "cleaningvalidation",
            "Cleaning validation",
            "cleaning limit",
            "Equipment and changeover",
            false,
            &[],
            "How much of one product may be left for the next on the same equipment, and what the swabs found.",
            [
                tr("cleaned", "Product cleaned away"),
                tr("following", "Next product"),
                n("pde", "Permitted daily exposure to the one cleaned away, mg"),
                n("previous_dose", "Smallest daily dose of the one cleaned away, mg"),
                field("batch", "Smallest batch of the next, kg", AMOUNT, true),
                field("dose", "Largest daily dose of the next, g", AMOUNT, true),
                n("surface", "Shared product-contact surface, cm²"),
                n("swab", "Area of one swab, cm²"),
                t("source", "Assessment or reference")
            ]
        ),
        register!(
            "cleaning-sample",
            "cleaning_sample",
            "cleaningsamples",
            "Cleaning swabs",
            "cleaning swab",
            "Sampling position",
            false,
            &[],
            "What each swab found after cleaning.",
            [
                tr("changeover", "Changeover (id or name of the cleaning limit)"),
                field("found", "Found on the swab, µg", AMOUNT, true),
                n("recovery", "Swab recovery, % (empty: 100)"),
                DATE
            ]
        ),
        // Methods of development and production (PRS-000 Section 43).
        register!(
            "kano-answer",
            "kano_answer",
            "kano",
            "Kano analysis",
            "Kano answer",
            "Feature",
            false,
            &[],
            "One respondent's two answers about a feature, and what all the answers make of it.",
            [
                t("product", "Product or group of features"),
                ch("functional", "If the product has it", KANO),
                ch("dysfunctional", "If the product lacks it", KANO)
            ]
        ),
        register!(
            "pugh-score",
            "pugh_score",
            "conceptselection",
            "Concept selection (Pugh)",
            "concept score",
            "Criterion",
            false,
            &[],
            "Each concept against the datum, criterion by criterion: better, the same or worse.",
            [
                tr("decision", "What is being chosen"),
                tr("concept", "Concept"),
                ch("score", "Against the datum", &["same", "better", "worse"]),
                n("weight", "Weight of the criterion (empty: 1)")
            ]
        ),
        register!(
            "make-buy",
            "make_buy",
            "makebuy",
            "Make or buy",
            "make-or-buy case",
            "Part or service",
            false,
            &[],
            "The cost of making against the cost of buying, and the number of pieces where they meet.",
            [
                field("make_each", "Make: cost per piece", AMOUNT, true),
                n("make_fixed", "Make: fixed cost (tooling, equipment)"),
                field("buy_each", "Buy: price per piece", AMOUNT, true),
                n("buy_fixed", "Buy: fixed cost"),
                n("pieces", "Pieces expected"),
                t("source", "Quote or basis")
            ]
        ),
        register!(
            "line-task",
            "line_task",
            "linebalancing",
            "Line balancing",
            "work element",
            "Work element",
            false,
            &[],
            "The work elements of a line, the station that does each, and how even the stations are.",
            [
                tr("line", "Line"),
                tr("station", "Station"),
                field("seconds", "Seconds", AMOUNT, true),
                n("takt", "Takt time of the line, seconds (on one element)")
            ]
        ),
        register!(
            "customer-need",
            "customer_need",
            "voc",
            "Voice of the customer",
            "customer need",
            "Need, in the customer's words",
            false,
            &[],
            "What customers need, how much it matters, and the requirement and measure it becomes.",
            [
                field(
                    "importance",
                    "Importance, 1 to 5",
                    RegisterKind::Number(1.0, 5.0),
                    true
                ),
                t("product", "Product"),
                t("segment", "Customer group"),
                t("requirement", "Requirement it is turned into"),
                t("measure", "How it is measured")
            ]
        ),
        register!(
            "dvp-item",
            "dvp_item",
            "dvpr",
            "Design verification plan (DVP&R)",
            "verification test",
            "Test",
            false,
            &["planned", "running", "passed", "failed", "cancelled"],
            "Each requirement of a design, the test that shows it is met, and what came of it.",
            [
                tr("product", "Product"),
                tr("requirement", "Requirement"),
                t("acceptance", "Acceptance criterion"),
                n("sample", "Samples"),
                DUE,
                t("method", "Method or standard"),
                t("report", "Report or evidence"),
                OWNER
            ]
        ),
        register!(
            "value-function",
            "value_function",
            "valueanalysis",
            "Value analysis",
            "function and its cost",
            "Function",
            false,
            &[],
            "What each function of a product matters against what it costs.",
            [
                tr("product", "Product or system"),
                field("importance", "Importance (one scale per product)", AMOUNT, true),
                field("cost", "Cost of providing it", AMOUNT, true)
            ]
        ),
        register!(
            "standard-profile",
            "standard_profile",
            "standardprofiles",
            "Standard material profiles",
            "standard profile",
            "Designation",
            true,
            &[],
            "Profiles that can be bought as they are, to design from before asking for a special section.",
            [
                ch(
                    "shape",
                    "Shape",
                    &[
                        "angle", "channel", "i_beam", "flat", "round_bar", "square_bar", "tube",
                        "extrusion", "other"
                    ]
                ),
                t("standard", "Standard or catalog"),
                t("size", "Cross-section dimensions"),
                n("stock_length", "Stock length, mm"),
                n("mass", "Mass, kg per metre"),
                n("price", "Price per metre"),
                n("lead_days", "Lead time, days"),
                t("supplier", "Supplier"),
                t("source", "Source and date of the figures")
            ]
        ),
        register!(
            "profile-use",
            "profile_use",
            "profilecutting",
            "Profile parts & cutting",
            "part cut from a profile",
            "Part",
            false,
            &[],
            "Parts cut from standard profiles, and what has to be bought for them.",
            [
                of("profile", "Profile", "standard-profile"),
                field("length", "Length of one piece, mm", AMOUNT, true),
                n("quantity", "Pieces (empty: 1)"),
                t("product", "Product"),
                n("kerf", "Cut width, mm")
            ]
        ),
        register!(
            "kanban-loop",
            "kanban_loop",
            "kanban",
            "Kanban & CONWIP",
            "kanban loop",
            "Item",
            false,
            &[],
            "How many cards a pull loop needs, from the demand and the time to replenish.",
            [
                field("demand", "Demand, pieces per day", AMOUNT, true),
                field("lead", "Replenishment time, days", AMOUNT, true),
                field("container", "Pieces per container", AMOUNT, true),
                n("safety", "Safety, %"),
                n("cards", "Cards in use")
            ]
        ),
        register!(
            "criticality",
            "criticality",
            "criticality",
            "Equipment criticality",
            "criticality rating",
            "Equipment",
            true,
            &[],
            "What a failure of each piece of equipment would do, and the class that follows.",
            [
                ch("safety", "Safety and environment", STAKE),
                ch("quality", "Product quality", STAKE),
                ch("delivery", "Delivery", STAKE),
                ch("backup", "Something else can take over", YES_NO),
                t("note", "Why")
            ]
        ),
        register!(
            "rcm-item",
            "rcm_item",
            "rcm",
            "Reliability-centred maintenance",
            "RCM item",
            "Failure mode",
            false,
            &[],
            "How each way a machine fails is noticed and prevented, and the task that follows.",
            [
                tr("equipment", "Equipment"),
                ch(
                    "consequence",
                    "What the failure does",
                    &["safety_environment", "operational", "non_operational"]
                ),
                ch("hidden", "Goes unnoticed in normal work", YES_NO),
                ch("monitorable", "A watched condition warns in time", YES_NO),
                ch("age_related", "Restoring or replacing by age prevents it", YES_NO),
                ch("findable", "A periodic test finds the hidden failure", YES_NO),
                t("function", "Function lost"),
                t("task", "Task chosen"),
                t("interval", "Interval")
            ]
        ),
        // The work instructions of the business functions, step by step (PRS-000 Section 50).
        register!(
            "guide-step",
            "guide_step",
            "guides",
            "Work instruction guides",
            "instruction step",
            "Program or project",
            false,
            &[],
            "The steps of the work instruction of each function, the evidence of each and the loops it took.",
            [
                ch("guide", "Work instruction", &crate::guides_model::GUIDE_IDS),
                field(
                    "step",
                    "Step number (see the instruction)",
                    RegisterKind::Number(1.0, 12.0),
                    true
                ),
                ch("verdict", "This attempt", &["open", "passed", "failed"]),
                t("evidence", "Evidence (report, record id)"),
                t("found", "What was found and changed"),
                DATE,
                OWNER
            ]
        ),
        // Who may be sent a record (ADR-0016): the latest classification of a record holds.
        register!(
            "classification",
            "classification",
            "classification",
            "Information classification",
            "classification",
            "Record id",
            false,
            &[],
            "How a record is classified, and so who it may be sent to. The latest entry of a record holds; earlier ones stay. A record that is not classified counts as internal.",
            [
                field(
                    "level",
                    "Classification",
                    RegisterKind::Choice(CLASSIFICATION),
                    true
                ),
                t("reason", "Reason"),
                DATE,
                OWNER
            ]
        ),
        // The markets the organization is in or wants to enter (PRS-000 Section 42.7).
        register!(
            "market",
            "market",
            "markets",
            "Markets & what applies there",
            "market",
            "Market or jurisdiction",
            true,
            &["target", "operating", "withdrawn"],
            "Where the organization sells or wants to, and the requirements not yet shown to be met.",
            [t("reference", "Decided in, or reference"), OWNER]
        ),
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
                t("process", "QMS process"),
                ch("classification", "Classification", CLASSIFICATION)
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
                DUE,
                field(
                    "market",
                    "Market it applies to",
                    RegisterKind::Record("market"),
                    false
                ),
                t("product", "Product it applies to")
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
        // The state of a product over its life, named and not guessed from its orders
        // (PRS-000 Section 49.3).
        register!(
            "product-life",
            "product_life",
            "productlife",
            "Product lifecycle",
            "product lifecycle",
            "Product",
            true,
            &[
                "introduction",
                "ramp_up",
                "steady_production",
                "end_of_life_notice",
                "service_only",
                "withdrawn"
            ],
            "The state of each product from its introduction to its withdrawal, how long it is served and what it costs over its life.",
            [
                t("customer", "Customer"),
                t("successor", "Successor"),
                t("last_order", "Last order accepted until (YYYY-MM-DD)"),
                t("served_until", "Spare parts and service until (YYYY-MM-DD)"),
                OWNER,
                t("due", "Next review (YYYY-MM-DD)"),
                n("cost_development", "Cost of development and tooling"),
                n("cost_production", "Cost of production over the life"),
                n("cost_support", "Cost of service and spare parts"),
                n("cost_end", "Cost of ending it"),
                t("basis", "Basis of the costs")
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
                n("packages", "Packages"),
                t("packaging", "Packaging")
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
                t("unit", "Unit"),
                n("hours", "Hours after loading")
            ]
        ),
        register!(
            "transport-validation",
            "transport_validation",
            "transportvalidation",
            "Transport validation",
            "validation",
            "Packaging, store or route",
            false,
            &[],
            "Packaging qualification, temperature mapping and route risk validation.",
            [
                ch(
                    "kind",
                    "Kind",
                    &[
                        "packaging_qualification",
                        "temperature_mapping",
                        "route_risk"
                    ]
                ),
                DATE,
                ch("outcome", "Outcome", OUTCOME),
                field(
                    "lower",
                    "Lowest held",
                    RegisterKind::Number(-1000.0, 1000.0),
                    false
                ),
                field(
                    "upper",
                    "Highest held",
                    RegisterKind::Number(-1000.0, 1000.0),
                    false
                ),
                n("hours", "Hours validated for"),
                NEXT,
                t("report", "Report")
            ]
        ),
        register!(
            "excursion-assessment",
            "excursion_assessment",
            "excursions",
            "Excursion assessments",
            "assessment",
            "Assessment",
            false,
            &[],
            "What was decided about goods whose conditions went outside the limits.",
            [
                of("shipment", "Shipment", "shipment"),
                DATE,
                ch(
                    "decision",
                    "Decision",
                    &["pending", "release", "reject", "return"]
                ),
                t("reason", "Reason"),
                t("by", "Decided by")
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
                n("price", "Price"),
                n("fixed", "Fixed costs and tooling"),
                n("volume", "Pieces planned"),
                t("basis", "Basis (prices, rates, assumptions)"),
                DATE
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
