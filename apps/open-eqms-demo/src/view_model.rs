//! View Models for the demo GUI (Baseline Section 12: the Runtime is GUI-agnostic, renderers
//! draw View Models).
//!
//! The primary View Model is the object workspace (PRS-000 Section 26: object -> context ->
//! layer -> isolate -> inspect): one object in the centre, its digital-thread context, the
//! semantic layers it has, and the active layer isolated to what is connected to it. Its
//! building blocks (KPI cards, tables, detail panel, findings, status pills) are shared with
//! the page View Models (`navigation`, `page`). Their menu is grouped as in the owner's
//! Open-EQMS M1 design (`open_eqms.html`); the pages themselves were first modelled on the
//! Open FMEA HTML example.
//!
//! Nothing here draws anything. `render_text` is the renderer the command line uses; a native
//! desktop renderer (ADR-0007, proposed) would draw the same structures.

use crate::diagram::Drawing;
use crate::gage_session::GageSession;
use std::fmt::Write;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tone {
    Red,
    Orange,
    Green,
    Blue,
}

impl Tone {
    /// The HTML version's pill rule: critical, extreme, high, overdue are red; progress,
    /// medium, review, planned, under analysis are orange; active, closed, completed,
    /// effective, low are green; everything else is blue.
    pub fn for_text(text: &str) -> Self {
        let text = text.to_lowercase();
        let any = |words: &[&str]| words.iter().any(|word| text.contains(word));
        if any(&["critical", "extreme", "high", "overdue"]) {
            Tone::Red
        } else if any(&["progress", "medium", "review", "planned", "under analysis"]) {
            Tone::Orange
        } else if any(&["active", "closed", "completed", "effective", "low"]) {
            Tone::Green
        } else {
            Tone::Blue
        }
    }

    /// Action Priority letters, which the word rule cannot see.
    pub fn for_priority(priority: &str) -> Self {
        match priority {
            "H" => Tone::Red,
            "M" => Tone::Orange,
            "L" => Tone::Green,
            _ => Tone::Blue,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Text(String),
    /// A record identity the user can open (the HTML version's id links).
    Link(String),
    Pill(String, Tone),
}

impl Cell {
    pub fn text(value: impl Into<String>) -> Self {
        Cell::Text(value.into())
    }

    pub fn pill(value: impl Into<String>) -> Self {
        let value = value.into();
        let tone = Tone::for_text(&value);
        Cell::Pill(value, tone)
    }

    pub fn plain(&self) -> String {
        match self {
            Cell::Text(text) | Cell::Link(text) => text.clone(),
            Cell::Pill(text, _) => format!("[{text}]"),
        }
    }

    /// Whether the cell is one short word, such as an identity or a date.
    fn plain_word(&self) -> bool {
        match self {
            Cell::Text(text) | Cell::Link(text) => {
                text.len() <= 24 && !text.contains(char::is_whitespace)
            }
            Cell::Pill(..) => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Kpi {
    pub label: String,
    pub value: String,
    pub foot: String,
    pub tone: Tone,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableRow {
    pub id: String,
    pub cells: Vec<Cell>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub title: String,
    pub columns: Vec<String>,
    pub rows: Vec<TableRow>,
}

impl Table {
    /// The rows that contain `text` in any cell, whatever the case. In an indented list
    /// (a structure tree) a match keeps the lines above it and the lines under it.
    pub fn filtered(&self, text: &str) -> Table {
        let needle = text.trim().to_lowercase();
        if needle.is_empty() {
            return self.clone();
        }
        let depth = self
            .rows
            .iter()
            .map(|row| {
                row.cells.first().map_or(0, |cell| {
                    let text = cell.plain();
                    text.len() - text.trim_start_matches(' ').len()
                })
            })
            .collect::<Vec<_>>();
        let hit = self
            .rows
            .iter()
            .map(|row| {
                row.cells
                    .iter()
                    .any(|cell| cell.plain().to_lowercase().contains(&needle))
            })
            .collect::<Vec<_>>();
        let mut keep = hit.clone();
        for index in (0..self.rows.len()).filter(|&index| hit[index]) {
            for under in index + 1..self.rows.len() {
                if depth[under] <= depth[index] {
                    break;
                }
                keep[under] = true;
            }
            let mut level = depth[index];
            for above in (0..index).rev() {
                if depth[above] < level {
                    keep[above] = true;
                    level = depth[above];
                }
            }
        }
        let rows = self
            .rows
            .iter()
            .zip(&keep)
            .filter(|(_, keep)| **keep)
            .map(|(row, _)| row.clone())
            .collect::<Vec<_>>();
        Table {
            title: format!(
                "{} ({} of {} shown for \"{}\")",
                self.title,
                rows.len(),
                self.rows.len(),
                text.trim()
            ),
            columns: self.columns.clone(),
            rows,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DetailPanel {
    pub title: String,
    pub fields: Vec<(String, Cell)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub title: String,
    pub items: Vec<String>,
}

impl Finding {
    /// A finding with nothing listed under it is no finding but a hint: what is not there
    /// yet, and what makes it.
    pub fn hint(&self) -> Option<String> {
        let mut letters = self.title.chars();
        let first = letters.next()?;
        self.items
            .is_empty()
            .then(|| first.to_uppercase().chain(letters).collect())
    }
}

/// A command the page offers, shown as a button in a graphical renderer.
#[derive(Clone, Debug, PartialEq)]
pub struct PageAction {
    pub label: String,
    pub command: String,
}

/// A line across a chart: a control limit, the centre line, a limit of the requirement.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartLine {
    pub label: String,
    pub value: f64,
    pub tone: Tone,
}

/// One set of bars of a chart: a value for each place along the bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSeries {
    pub label: String,
    pub values: Vec<f64>,
    pub tone: Tone,
}

/// A chart of values in the order they come: a line through `points` with horizontal lines
/// and the points to draw as a signal, and/or sets of `bars` side by side at each place, with
/// what each place is written under it. The renderers draw it; nothing about the data is decided
/// there.
#[derive(Clone, Debug, PartialEq)]
pub struct Chart {
    pub title: String,
    pub points: Vec<f64>,
    pub lines: Vec<ChartLine>,
    /// Indexes into `points`.
    pub flagged: Vec<usize>,
    pub bars: Vec<ChartSeries>,
    /// What each place along the bottom is (a date, a name); may be empty.
    pub labels: Vec<String>,
    /// What is expected after the last point, with its range; empty for a chart of what was.
    pub forecast: Vec<crate::forecast::Expected>,
    /// Records and what connects them, instead of values.
    pub graph: Option<Graph>,
    /// For a scatter plot, where each of `points` stands across; empty for points in their order.
    pub across: Vec<f64>,
}

/// Records as boxes in columns, and lines between the ones that name each other. The layout is
/// decided here; the renderers only draw it.
#[derive(Clone, Debug, PartialEq)]
pub struct Graph {
    pub nodes: Vec<GraphNode>,
    /// Indexes into `nodes`.
    pub edges: Vec<(usize, usize)>,
    pub shape: GraphShape,
}

/// How the nodes of a graph are to be drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphShape {
    /// Records in columns, joined where they name each other.
    Columns,
    /// The causes of a problem on the bones of a fish (`diagram`).
    Fishbone,
    /// Suppliers, inputs, process, outputs, customers (`diagram`).
    Sipoc,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GraphNode {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub column: usize,
    pub row: usize,
    pub tone: Tone,
}

impl GraphNode {
    /// The identity written in the box: the record of a selection such as `claims_tree_q-0012`.
    pub fn shown_id(&self) -> &str {
        match self.id.rsplit_once('_') {
            Some((_, "-")) => "",
            Some((_, id)) => id,
            None => &self.id,
        }
    }
}

impl Graph {
    pub fn columns(&self) -> usize {
        self.nodes
            .iter()
            .map(|node| node.column + 1)
            .max()
            .unwrap_or(0)
    }

    pub fn rows(&self) -> usize {
        self.nodes
            .iter()
            .map(|node| node.row + 1)
            .max()
            .unwrap_or(0)
    }
}

impl Chart {
    /// Where each point stands across, from 0 to 1, when the chart is a scatter plot.
    pub fn spread_across(&self) -> Option<Vec<f64>> {
        let (low, high) = self.across_range()?;
        Some(
            self.across
                .iter()
                .map(|value| {
                    if high > low {
                        (value - low) / (high - low)
                    } else {
                        0.5
                    }
                })
                .collect(),
        )
    }

    /// The least and the most of the numbers across a scatter plot.
    pub fn across_range(&self) -> Option<(f64, f64)> {
        (!self.across.is_empty() && self.across.len() == self.points.len()).then(|| {
            self.across
                .iter()
                .fold((f64::MAX, f64::MIN), |(low, high), value| {
                    (low.min(*value), high.max(*value))
                })
        })
    }

    /// How many places there are along the bottom.
    pub fn places(&self) -> usize {
        self.bars
            .iter()
            .map(|series| series.values.len())
            .chain([self.points.len() + self.forecast.len()])
            .max()
            .unwrap_or(0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub id: String,
    pub title: String,
    pub description: String,
    pub actions: Vec<PageAction>,
    pub kpis: Vec<Kpi>,
    pub charts: Vec<Chart>,
    pub tables: Vec<Table>,
    pub detail: Option<DetailPanel>,
    pub findings: Vec<Finding>,
}

impl Page {
    /// The record of the first row of the first table: what a page without a selection shows.
    pub fn first_row(&self) -> Option<String> {
        self.tables
            .first()
            .and_then(|table| table.rows.first())
            .map(|row| row.id.clone())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NavItem {
    pub id: &'static str,
    pub title: &'static str,
    /// The M1 menu entry the page belongs to (Quality, Engineering, Risks, ...).
    pub area: &'static str,
    /// Whether the demo can show this page yet.
    pub available: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NavSection {
    pub title: &'static str,
    pub items: Vec<NavItem>,
}

impl NavSection {
    /// The menu entries of the group, each with its pages, in menu order.
    pub fn areas(&self) -> Vec<(&'static str, Vec<&NavItem>)> {
        let mut areas = Vec::<(&'static str, Vec<&NavItem>)>::new();
        for item in &self.items {
            match areas.iter_mut().find(|(area, _)| *area == item.area) {
                Some((_, pages)) => pages.push(item),
                None => areas.push((item.area, vec![item])),
            }
        }
        areas
    }
}

/// Page identities the demo can build: every entry of the menu, in its order.
pub const AVAILABLE_PAGES: [&str; 254] = [
    "dashboard",
    "processvalidation",
    "processparameters",
    "qualificationbatches",
    "systemvalidation",
    "systemassurance",
    "oee",
    "methodvalidation",
    "methodresults",
    "cleaningvalidation",
    "cleaningsamples",
    "objecttimeline",
    "home",
    "guidelines",
    "projectdocs",
    "partscope",
    "layouts",
    "analyses",
    "software",
    "projectfolder",
    "graph",
    "predictions",
    "charts",
    "projects",
    "projectteam",
    "portfolio",
    "projectplanning",
    "projectresources",
    "projectrisks",
    "research",
    "hypotheses",
    "researchknowledge",
    "development",
    "requirements",
    "concepts",
    "stagegates",
    "dfmea",
    "dfma",
    "dfa",
    "dfm",
    "drawings",
    "designbom",
    "designelements",
    "interfaces",
    "pdiagrams",
    "softwarechars",
    "requirementgaps",
    "tolerances",
    "developmentcontrols",
    "apqp",
    "systemchars",
    "processflow",
    "bom",
    "engineeringchanges",
    "industrialization",
    "riskmatrix",
    "risktrajectory",
    "changeimpact",
    "operations",
    "processes",
    "processmapping",
    "standardwork",
    "processimprovement",
    "production",
    "productionbom",
    "materialbom",
    "productionresources",
    "meetings",
    "maintenance",
    "preventivemaintenance",
    "productionmaintenance",
    "servicebom",
    "activity",
    "plants",
    "plantstructure",
    "plantplanning",
    "facilities",
    "plantbom",
    "equipmentbom",
    "toolingbom",
    "plantmaterial",
    "processctrl",
    "spc",
    "msa",
    "productcontrols",
    "calibration",
    "uncertainty",
    "acceptancesampling",
    "kano",
    "conceptselection",
    "makebuy",
    "linebalancing",
    "markets",
    "classification",
    "voc",
    "valueanalysis",
    "dvpr",
    "standardprofiles",
    "profilecutting",
    "kanban",
    "criticality",
    "rcm",
    "guides",
    "ppap",
    "audits",
    "nonconformities",
    "capa",
    "pfmea",
    "functions",
    "failuremodes",
    "effects",
    "causes",
    "prevention",
    "detection",
    "actions",
    "claims",
    "eightd",
    "why",
    "ishikawa",
    "pokayoke",
    "evidence",
    "validation",
    "instructions",
    "toolvalidation",
    "learningcases",
    "reviewschedules",
    "fmeateam",
    "fmeaprojects",
    "aar",
    "lessons",
    "claimtimeline",
    "problemsolving",
    "problementries",
    "problemhypotheses",
    "problemevidence",
    "resilience",
    "duedates",
    "knowhow",
    "knowhowreuse",
    "failurecatalog",
    "failurecatalogproduction",
    "failurecatalogmaintenance",
    "failurecatalogquality",
    "failurecatalogdesign",
    "failurecatalogehs",
    "failurecataloglogistics",
    "validationtests",
    "validationplans",
    "testplans",
    "verificationplans",
    "testresults",
    "documents",
    "qms",
    "qmsdocuments",
    "qmsapprovals",
    "qmsrecords",
    "qmssystem",
    "departmentdocs",
    "communications",
    "communicationtimeline",
    "compliance",
    "qualification",
    "managementreview",
    "people",
    "roles",
    "onboarding",
    "skillsmatrix",
    "qualificationmatrix",
    "coveragematrix",
    "trainingneeds",
    "knowledgetransfer",
    "education",
    "courses",
    "training",
    "practicaltraining",
    "certifications",
    "waste",
    "materialbalance",
    "safety",
    "safetyprevention",
    "environment",
    "emergencies",
    "emergencyplans",
    "datacatalog",
    "masterdata",
    "dataquality",
    "dataintegration",
    "sensors",
    "sensorguidelines",
    "telemetry",
    "automation",
    "automationflows",
    "automationexceptions",
    "twins",
    "twinmodels",
    "twinscenarios",
    "twincomparison",
    "kpi",
    "aipilot",
    "aidata",
    "aiprediction",
    "aioperations",
    "aiscenarios",
    "aidocuments",
    "aiactions",
    "aimonitoring",
    "prospects",
    "salesoverview",
    "sales",
    "quotations",
    "contracts",
    "service",
    "productlife",
    "suppliers",
    "customers",
    "supplychain",
    "demandplanning",
    "procurement",
    "supplyrisk",
    "logistics",
    "inventory",
    "logisticsbom",
    "packaging",
    "reverselogistics",
    "transport",
    "delivery",
    "coldchain",
    "transportvalidation",
    "excursions",
    "finance",
    "budgets",
    "investments",
    "investors",
    "costs",
    "costmodels",
    "costofquality",
    "costreduction",
    "improvement",
    "pdca",
    "a3",
    "dmaic",
    "doe",
    "pestel",
    "swot",
    "methods",
    "enterprise",
    "enterprisestrategy",
    "enterprisegovernance",
    "enterprisecapabilities",
    "enterpriseperformance",
    "enterprisecontent",
    "contentapplicability",
    "contentrelease",
    "administration",
];

/// The line of the long list of Quality pages a page is listed under, so that the list reads in
/// groups. `None` for a page of a short list.
pub fn menu_group(page: &str) -> Option<&'static str> {
    Some(match page {
        "processctrl" | "spc" | "msa" => "Control",
        "pfmea" | "functions" | "failuremodes" | "effects" | "causes" | "prevention"
        | "detection" | "actions" => "Failure analysis",
        "claims" | "eightd" | "why" | "ishikawa" | "pokayoke" => "Problem solving",
        "evidence" | "validation" | "instructions" | "toolvalidation" => "Evidence & instructions",
        "learningcases" | "reviewschedules" | "fmeateam" | "fmeaprojects" | "aar" | "lessons"
        | "knowhow" | "knowhowreuse" => "Knowledge & reviews",
        "claimtimeline" | "problemsolving" | "problementries" | "problemhypotheses"
        | "problemevidence" | "objecttimeline" => "Investigation",
        _ => return None,
    })
}

type NavArea = (&'static str, &'static [(&'static str, &'static str)]);

/// M1 navigation extended with the owner's enterprise domains (2026-12-08).
/// A menu entry does not imply an implemented page; AVAILABLE_PAGES is authoritative.
const M1_NAVIGATION: &[(&str, &[NavArea])] = &[
    (
        "Workplace",
        &[
            ("Home", &[("home", "Command center")]),
            ("Dashboard", &[("dashboard", "Dashboard")]),
            ("Guidelines", &[("guidelines", "Guidelines")]),
            ("Due and overdue", &[("duedates", "Due and overdue")]),
            ("Project documents", &[("projectdocs", "Project documents")]),
            ("Part scope", &[("partscope", "Part scope")]),
            ("Relationship graph", &[("graph", "Relationship graph")]),
            ("Predictions", &[("predictions", "Predictions")]),
            ("Charts & diagrams", &[("charts", "Charts & diagrams")]),
            ("Layouts & views", &[("layouts", "Layouts & views")]),
            ("Analyses", &[("analyses", "Analyses")]),
            (
                "Project folder",
                &[
                    ("projectfolder", "Project folder"),
                    ("software", "Software"),
                ],
            ),
            (
                "Projects & tasks",
                &[
                    ("projects", "Projects & tasks"),
                    ("projectteam", "Project team & responsibilities"),
                    ("portfolio", "Portfolio & programs"),
                    ("projectplanning", "WBS, schedule & milestones"),
                    ("projectresources", "Resources, budget & capacity"),
                    ("projectrisks", "RAID & project changes"),
                ],
            ),
            (
                "Work instruction guides",
                &[("guides", "Work instruction guides")],
            ),
        ],
    ),
    (
        "Research & Engineering",
        &[
            (
                "Research",
                &[
                    ("research", "Research & technology roadmap"),
                    ("hypotheses", "Hypotheses & experiments"),
                    (
                        "researchknowledge",
                        "Research evidence & knowledge transfer",
                    ),
                ],
            ),
            (
                "Development & Design",
                &[
                    ("development", "Product development"),
                    ("requirements", "Requirements & QFD"),
                    ("concepts", "Concept reviews"),
                    ("dfmea", "DFMEA"),
                    ("dfma", "DFMA overview"),
                    ("dfa", "Design for Assembly"),
                    ("dfm", "Design for Manufacturing"),
                    ("drawings", "Drawings & design records"),
                    ("designbom", "Design BOM / EBOM"),
                    ("designelements", "Design elements"),
                    ("interfaces", "Interfaces"),
                    ("pdiagrams", "Parameter diagrams (P-Diagram)"),
                    ("softwarechars", "Software characteristics"),
                    ("requirementgaps", "Requirement gaps"),
                    ("tolerances", "Tolerance tables"),
                    ("developmentcontrols", "Verification & validation"),
                    ("apqp", "APQP & launch"),
                    ("stagegates", "Stage gates"),
                    ("conceptselection", "Concept selection (Pugh)"),
                    ("kano", "Kano analysis"),
                    ("voc", "Voice of the customer"),
                    ("valueanalysis", "Value analysis"),
                    ("dvpr", "Design verification plan (DVP&R)"),
                    ("standardprofiles", "Standard material profiles"),
                    ("profilecutting", "Profile parts & cutting"),
                ],
            ),
            (
                "Engineering",
                &[
                    ("systemchars", "System Characteristics"),
                    ("processflow", "Process Flow"),
                    ("bom", "BOM, specifications & configuration"),
                    ("engineeringchanges", "Engineering changes & release"),
                    ("industrialization", "Industrialization & tooling"),
                ],
            ),
            (
                "Risks",
                &[
                    ("riskmatrix", "Risk Matrix"),
                    ("risktrajectory", "Risk Trajectory & Propagation"),
                    ("changeimpact", "Change Impact"),
                ],
            ),
        ],
    ),
    (
        "Operations",
        &[
            ("Operations", &[("operations", "Operations")]),
            (
                "Process Management",
                &[
                    ("processes", "Process architecture & ownership"),
                    ("processmapping", "SIPOC, BPMN & Turtle diagrams"),
                    ("standardwork", "Standard work & process performance"),
                    ("processimprovement", "VSM, Lean & process improvement"),
                ],
            ),
            (
                "Production",
                &[
                    ("production", "Production"),
                    ("productionbom", "Process BOM"),
                    ("materialbom", "Materials & recipes"),
                    ("productionresources", "Resource requirements"),
                    ("meetings", "Daily & quality meetings"),
                    ("linebalancing", "Line balancing"),
                    ("kanban", "Kanban & CONWIP"),
                    ("oee", "OEE"),
                ],
            ),
            (
                "Maintenance",
                &[
                    ("maintenance", "Maintenance"),
                    ("preventivemaintenance", "Preventive maintenance plans"),
                    (
                        "productionmaintenance",
                        "Production maintenance & autonomous care",
                    ),
                    ("servicebom", "Service BOM & spares"),
                    ("criticality", "Equipment criticality"),
                    ("rcm", "Reliability-centred maintenance"),
                ],
            ),
            ("Activity", &[("activity", "Activity Graph")]),
        ],
    ),
    (
        "Plant Management",
        &[(
            "Plants & sites",
            &[
                ("plants", "Plant selection & profiles"),
                ("plantstructure", "Areas, lines, cells & work centers"),
                ("plantplanning", "Layout, capacity & commissioning"),
                ("facilities", "Facilities, utilities & energy"),
                ("plantbom", "Plant structure & asset BOM"),
                ("equipmentbom", "Equipment & machine BOM"),
                ("toolingbom", "Tools, fixtures & work resources"),
                ("plantmaterial", "Plant material & logistics links"),
            ],
        )],
    ),
    (
        "Quality & Compliance",
        &[
            (
                "Quality",
                &[
                    ("processctrl", "Control Plan"),
                    ("spc", "SPC Control Charts"),
                    ("msa", "MSA Gage R&R"),
                    ("productcontrols", "Product Control Plan"),
                    ("calibration", "Calibration & measurement systems"),
                    ("ppap", "PPAP & product approval"),
                    ("audits", "Audits & findings"),
                    ("nonconformities", "Nonconformities & disposition"),
                    ("capa", "CAPA & effectiveness"),
                    ("pfmea", "PFMEA"),
                    ("functions", "Functions"),
                    ("failuremodes", "Failure Modes"),
                    ("effects", "Effects"),
                    ("causes", "Causes"),
                    ("prevention", "Prevention Controls"),
                    ("detection", "Detection Controls"),
                    ("actions", "Actions"),
                    ("claims", "Customer Claims"),
                    ("eightd", "8D Problem Solving"),
                    ("why", "5 Why"),
                    ("ishikawa", "Ishikawa / 6M"),
                    ("pokayoke", "Poka-Yoke"),
                    ("evidence", "Evidence & Tests"),
                    ("validation", "Validation Trajectory"),
                    ("instructions", "Work Instructions"),
                    ("toolvalidation", "Tool validation"),
                    ("learningcases", "Learning cases"),
                    ("reviewschedules", "Review schedules"),
                    ("fmeateam", "FMEA team"),
                    ("fmeaprojects", "FMEA projects"),
                    ("aar", "After action reviews"),
                    ("lessons", "Lessons learned"),
                    ("knowhow", "Know-how"),
                    ("knowhowreuse", "Reuse of know-how"),
                    ("claimtimeline", "Before the claim"),
                    ("problemsolving", "Problem solving"),
                    ("problementries", "Problem steps"),
                    ("problemhypotheses", "Possible causes"),
                    ("problemevidence", "Problem evidence"),
                    ("objecttimeline", "Timeline across areas"),
                    ("uncertainty", "Measurement uncertainty"),
                    ("acceptancesampling", "Acceptance sampling"),
                ],
            ),
            (
                "Failure catalog",
                &[
                    ("failurecatalog", "Failure catalog, all areas"),
                    ("failurecatalogproduction", "Production failures"),
                    (
                        "failurecatalogmaintenance",
                        "Equipment & maintenance failures",
                    ),
                    ("failurecatalogquality", "Product & quality failures"),
                    ("failurecatalogdesign", "Design & engineering failures"),
                    ("failurecatalogehs", "Safety & environment failures"),
                    (
                        "failurecataloglogistics",
                        "Supply, logistics & transport failures",
                    ),
                ],
            ),
            (
                "Validations & Tests",
                &[
                    ("validationtests", "Validations & Tests overview"),
                    ("validationplans", "Validation plans & protocols"),
                    ("testplans", "Test plans, methods & acceptance criteria"),
                    ("verificationplans", "Verification plans & records"),
                    ("testresults", "Test results & deviations"),
                    ("methodvalidation", "Analytical method validation"),
                    ("methodresults", "Method validation results"),
                    ("cleaningvalidation", "Cleaning validation"),
                    ("cleaningsamples", "Cleaning swabs"),
                    ("systemvalidation", "System validation"),
                    ("systemassurance", "System assurance records"),
                    ("processvalidation", "Process validation"),
                    ("processparameters", "Critical parameters"),
                    ("qualificationbatches", "Qualification batches"),
                ],
            ),
            ("Documents", &[("documents", "Documents")]),
            (
                "QMS Management",
                &[
                    ("qms", "QMS policies, objectives & scope"),
                    ("qmsdocuments", "Document control & revisions"),
                    ("qmsapprovals", "Review, approval & publication"),
                    ("qmsrecords", "Records, retention & distribution"),
                    ("qmssystem", "QMS processes & responsibilities"),
                    ("departmentdocs", "Documents between departments"),
                    ("communications", "Communications (mail & notes)"),
                    ("communicationtimeline", "Communication timeline"),
                ],
            ),
            (
                "Compliance",
                &[
                    ("compliance", "Requirements & compliance evidence"),
                    ("qualification", "Qualification & validation planning"),
                    ("managementreview", "Management review"),
                    ("markets", "Markets & what applies there"),
                    ("classification", "Information classification"),
                ],
            ),
        ],
    ),
    (
        "People & Organization",
        &[
            (
                "HR & organization",
                &[
                    ("people", "Employees & organization"),
                    ("roles", "Roles & responsibilities"),
                    ("onboarding", "Recruitment, onboarding & offboarding"),
                ],
            ),
            (
                "Competence & coverage",
                &[
                    ("skillsmatrix", "Employee skills matrix"),
                    (
                        "qualificationmatrix",
                        "Qualification & authorization matrix",
                    ),
                    ("coveragematrix", "Shift, substitution & coverage matrix"),
                    ("trainingneeds", "Training needs & effectiveness"),
                    ("knowledgetransfer", "Knowledge transfer & succession"),
                    ("resilience", "Resilience"),
                ],
            ),
            (
                "Education & Training",
                &[
                    ("education", "Learning paths"),
                    ("courses", "Courses & sessions"),
                    ("training", "Training"),
                    ("practicaltraining", "Practice & mentoring"),
                    ("certifications", "Assessments & renewal"),
                ],
            ),
        ],
    ),
    (
        "Environment, Health & Safety",
        &[
            (
                "Waste & circularity",
                &[
                    ("waste", "Waste streams & disposal"),
                    ("materialbalance", "Material balance, reuse & recycling"),
                ],
            ),
            (
                "Health & safety",
                &[
                    ("safety", "Hazards, incidents & near misses"),
                    ("safetyprevention", "Prevention & safety measures"),
                    ("environment", "Environmental aspects & objectives"),
                    ("emergencies", "Emergency preparedness & continuity"),
                    ("emergencyplans", "Emergency plans, drills & contacts"),
                ],
            ),
        ],
    ),
    (
        "Data & Analytics",
        &[
            (
                "Data Management",
                &[
                    ("datacatalog", "Data catalogue & ownership"),
                    ("masterdata", "Master data & semantic mapping"),
                    ("dataquality", "Data quality, lineage & retention"),
                    ("dataintegration", "Sources, ingestion & interfaces"),
                ],
            ),
            (
                "Sensors & telemetry",
                &[
                    ("sensors", "Sensor registry & measurement chains"),
                    ("sensorguidelines", "Sensing & acquisition guidelines"),
                    ("telemetry", "Telemetry, events & signal quality"),
                ],
            ),
            (
                "Automation",
                &[
                    ("automation", "Automation scope & readiness"),
                    ("automationflows", "End-to-end automation workflows"),
                    ("automationexceptions", "Exceptions, fallback & recovery"),
                ],
            ),
            (
                "Digital Twins",
                &[
                    ("twins", "Twin registry & physical links"),
                    ("twinmodels", "Model versions & validation"),
                    ("twinscenarios", "Simulation & what-if scenarios"),
                    ("twincomparison", "Observed vs predicted state"),
                ],
            ),
            ("Analytics", &[("kpi", "KPIs")]),
        ],
    ),
    (
        "AI Pilot",
        &[(
            "Pilot workspace",
            &[
                ("aipilot", "AI Pilot overview & evidence"),
                ("aidata", "Data readiness & authorized context"),
                ("aiprediction", "Predictive analyses & uncertainty"),
                ("aioperations", "Operations overview & alerts"),
                ("aiscenarios", "Twin scenarios & alternatives"),
                ("aidocuments", "QMS drafts & document assistance"),
                ("aiactions", "Proposals, approvals & follow-up"),
                ("aimonitoring", "Model quality, drift & feedback"),
            ],
        )],
    ),
    (
        "Sales & Value Chain",
        &[
            (
                "Sales",
                &[
                    ("sales", "Leads & opportunities"),
                    ("quotations", "RFQ, feasibility & quotations"),
                    ("contracts", "Contract review & order handover"),
                    ("service", "After-sales, warranty & service"),
                    ("prospects", "Prospects (potential customers)"),
                    ("salesoverview", "Sales overview"),
                    ("productlife", "Product lifecycle"),
                ],
            ),
            ("Suppliers", &[("suppliers", "Suppliers")]),
            ("Customers", &[("customers", "Customers")]),
            (
                "Supply Chain",
                &[
                    ("supplychain", "Supply network & sourcing"),
                    ("demandplanning", "Demand, S&OP & supply planning"),
                    ("procurement", "Procurement & supplier development"),
                    ("supplyrisk", "Supply continuity & risk"),
                    ("makebuy", "Make or buy"),
                ],
            ),
            (
                "Logistics",
                &[
                    ("logistics", "Warehousing & internal logistics"),
                    ("inventory", "Inventory, lots & traceability"),
                    ("logisticsbom", "Packaging, kits & logistics BOM"),
                    ("packaging", "Packaging & handling"),
                    ("reverselogistics", "Returns & reverse logistics"),
                ],
            ),
            (
                "Transport",
                &[
                    ("transport", "Shipments, routes & carriers"),
                    ("delivery", "Delivery evidence & transport deviations"),
                    ("coldchain", "Transport conditions & cold chain"),
                    ("transportvalidation", "Transport validation"),
                    ("excursions", "Excursion assessments"),
                ],
            ),
        ],
    ),
    (
        "Finance & Cost",
        &[
            (
                "Finance",
                &[
                    ("finance", "Finance overview"),
                    ("budgets", "Budgets & forecasts"),
                    ("investments", "Investments & asset value"),
                    ("investors", "Investors & funding"),
                ],
            ),
            (
                "Cost management",
                &[
                    ("costs", "Cost management"),
                    ("costmodels", "Product & process costing"),
                    ("costofquality", "Cost of quality & of poor quality"),
                    ("costreduction", "Variances & cost reduction"),
                ],
            ),
        ],
    ),
    (
        "Improvement & Knowledge",
        &[(
            "Improvement methods",
            &[
                ("improvement", "Improvement portfolio & lessons learned"),
                ("pdca", "PDCA & Kaizen"),
                ("a3", "A3 problem solving"),
                ("dmaic", "DMAIC & Six Sigma"),
                ("doe", "Design of Experiments"),
                ("pestel", "PESTEL analysis"),
                ("swot", "SWOT analysis"),
                ("methods", "Methodology catalogue & relationships"),
            ],
        )],
    ),
    (
        "Enterprise",
        &[
            (
                "Enterprise Management",
                &[
                    ("enterprise", "Group, entities & operating model"),
                    ("enterprisestrategy", "Strategy, objectives & portfolio"),
                    ("enterprisegovernance", "Governance, policies & delegation"),
                    (
                        "enterprisecapabilities",
                        "Capabilities & cross-site processes",
                    ),
                    ("enterpriseperformance", "Performance, cost & continuity"),
                ],
            ),
            (
                "Enterprise Content",
                &[
                    ("enterprisecontent", "Shared templates & method libraries"),
                    (
                        "contentapplicability",
                        "Content applicability & local variants",
                    ),
                    ("contentrelease", "Content revisions & rollout"),
                ],
            ),
        ],
    ),
    (
        "System",
        &[("Administration", &[("administration", "Administration")])],
    ),
];

/// The navigation, grouped as in the owner's Open-EQMS M1 design.
pub fn navigation() -> Vec<NavSection> {
    M1_NAVIGATION
        .iter()
        .map(|(title, areas)| NavSection {
            title,
            items: areas
                .iter()
                .flat_map(|(area, pages)| {
                    pages.iter().map(|(id, title)| NavItem {
                        id,
                        title,
                        area,
                        available: AVAILABLE_PAGES.contains(id),
                    })
                })
                .collect(),
        })
        .collect()
}

pub fn render_navigation(sections: &[NavSection]) -> String {
    let mut output = String::from("Navigation (pages marked * can be shown with `page <id>`)\n");
    for section in sections {
        let _ = writeln!(output, "  {}", section.title);
        let mut area = "";
        let headed = section.items.iter().any(|item| {
            section
                .items
                .iter()
                .filter(|other| other.area == item.area)
                .count()
                > 1
        });
        for item in &section.items {
            // Area headings in a group where some area holds more than one page; then every
            // area of that group gets one, so no entry reads as part of the area above it.
            if item.area != area {
                area = item.area;
                if headed {
                    let _ = writeln!(output, "   {area}:");
                }
            }
            let _ = writeln!(
                output,
                "    {} {:<16} {}",
                if item.available { "*" } else { " " },
                item.id,
                item.title
            );
        }
    }
    output
}

/// Up to this many points of a line are each labelled with their value.
pub const FEW_POINTS: usize = 12;

/// The lowest and the highest value a chart has to show, with a little room around them.
pub fn chart_range(chart: &Chart) -> (f64, f64) {
    let values = chart
        .points
        .iter()
        .copied()
        .chain(chart.lines.iter().map(|line| line.value))
        .chain(
            chart
                .forecast
                .iter()
                .flat_map(|expected| [expected.low, expected.high]),
        )
        .chain(
            chart
                .bars
                .iter()
                .flat_map(|series| series.values.iter().copied()),
        )
        .chain(if chart.bars.is_empty() {
            None
        } else {
            Some(0.0)
        });
    let (mut low, mut high) = values.fold((f64::MAX, f64::MIN), |(low, high), value| {
        (low.min(value), high.max(value))
    });
    if low > high {
        return (0.0, 1.0);
    }
    if (high - low).abs() < f64::EPSILON {
        low -= 1.0;
        high += 1.0;
    }
    let room = (high - low) * 0.05;
    (low - room, high + room)
}

/// A chart of bars as text: one line for each place along the bottom, a row of `#` for each set
/// of bars, as long as the value is.
fn render_bars(output: &mut String, chart: &Chart) {
    const WIDTH: f64 = 24.0;
    const MOST_PLACES: usize = 40;
    let (_, high) = chart_range(chart);
    let _ = writeln!(
        output,
        "    {}",
        chart
            .bars
            .iter()
            .map(|series| format!("{} (#)", series.label))
            .collect::<Vec<_>>()
            .join(" | ")
    );
    let places = chart.places();
    if places == 0 {
        let _ = writeln!(output, "    nothing yet");
        return;
    }
    let skipped = places.saturating_sub(MOST_PLACES);
    for place in skipped..places {
        let label = chart
            .labels
            .get(place)
            .cloned()
            .unwrap_or_else(|| (place + 1).to_string());
        let cells = chart
            .bars
            .iter()
            .map(|series| {
                let value = series.values.get(place).copied().unwrap_or(0.0);
                let length = if high > 0.0 {
                    (value / high * WIDTH).round().max(0.0) as usize
                } else {
                    0
                };
                format!(
                    "{:<24} {:>8}",
                    "#".repeat(length),
                    crate::spc_model::figure(value)
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
        let _ = writeln!(output, "    {label:<12} {cells}");
    }
    if skipped > 0 {
        let _ = writeln!(output, "    (the last {MOST_PLACES} of {places} places)");
    }
}

/// A chart as a plot of characters: `o` a point, `X` a point that is a signal, `-` a limit,
/// `.` another line.
fn render_chart(output: &mut String, chart: &Chart) {
    const ROWS: usize = 9;
    const MOST_POINTS: usize = 60;
    let _ = writeln!(output, "  {}", chart.title);
    if let Some(graph) = &chart.graph {
        if graph.shape != GraphShape::Columns {
            for line in graph.outline() {
                let _ = writeln!(output, "    {line}");
            }
            return;
        }
        for &(a, b) in &graph.edges {
            if let (Some(a), Some(b)) = (graph.nodes.get(a), graph.nodes.get(b)) {
                let _ = writeln!(output, "    {} {} -- {} {}", a.id, a.title, b.id, b.title);
            }
        }
        return;
    }
    if !chart.lines.is_empty() {
        let _ = writeln!(
            output,
            "    {}",
            chart
                .lines
                .iter()
                .map(|line| format!("{} {}", line.label, crate::spc_model::figure(line.value)))
                .collect::<Vec<_>>()
                .join(" | ")
        );
    }
    if !chart.bars.is_empty() {
        render_bars(output, chart);
        return;
    }
    if chart.points.is_empty() {
        let _ = writeln!(output, "    no values yet");
        return;
    }
    let (low, high) = chart_range(chart);
    if let (Some(places), Some((left, right))) = (chart.spread_across(), chart.across_range()) {
        let mut grid = vec![vec![' '; MOST_POINTS]; ROWS];
        for (place, value) in places.iter().zip(&chart.points) {
            let row = ((high - value) / (high - low) * (ROWS - 1) as f64).round() as usize;
            let column = (place * (MOST_POINTS - 1) as f64).round() as usize;
            grid[row.min(ROWS - 1)][column.min(MOST_POINTS - 1)] = 'o';
        }
        for (row, cells) in grid.iter().enumerate() {
            let value = high - (high - low) * row as f64 / (ROWS - 1) as f64;
            let _ = writeln!(
                output,
                "    {:>9} |{}",
                crate::spc_model::figure(value),
                cells.iter().collect::<String>().trim_end()
            );
        }
        let _ = writeln!(
            output,
            "    across from {} to {}",
            crate::spc_model::figure(left),
            crate::spc_model::figure(right)
        );
        return;
    }
    let skipped = chart.points.len().saturating_sub(MOST_POINTS);
    let row_of = |value: f64| {
        (((high - value) / (high - low)) * (ROWS - 1) as f64)
            .round()
            .clamp(0.0, (ROWS - 1) as f64) as usize
    };
    let mut grid = vec![vec![' '; chart.points.len() - skipped]; ROWS];
    for line in &chart.lines {
        let mark = if line.tone == Tone::Red { '-' } else { '.' };
        grid[row_of(line.value)]
            .iter_mut()
            .for_each(|cell| *cell = mark);
    }
    for (index, point) in chart.points.iter().enumerate().skip(skipped) {
        grid[row_of(*point)][index - skipped] = if chart.flagged.contains(&index) {
            'X'
        } else {
            'o'
        };
    }
    for (row, cells) in grid.iter().enumerate() {
        let value = high - (high - low) * row as f64 / (ROWS - 1) as f64;
        let _ = writeln!(
            output,
            "    {:>9} |{}",
            crate::spc_model::figure(value),
            cells.iter().collect::<String>().trim_end()
        );
    }
    if skipped > 0 {
        let _ = writeln!(
            output,
            "    (the last {MOST_POINTS} of {} points)",
            chart.points.len()
        );
    }
    if !chart.forecast.is_empty() {
        let figure = crate::spc_model::figure;
        let expected = chart
            .forecast
            .iter()
            .map(|next| {
                format!(
                    "{} ({} to {})",
                    figure(next.value),
                    figure(next.low),
                    figure(next.high)
                )
            })
            .collect::<Vec<_>>();
        let _ = writeln!(output, "    expected next: {}", expected.join(", "));
    }
}

/// Draws a page as text: header, actions, KPI cards, charts, tables with aligned columns,
/// the detail panel and the findings.
pub fn render_text(page: &Page) -> String {
    let mut output = format!("{}\n  {}\n", page.title, page.description);
    if !page.actions.is_empty() {
        let _ = writeln!(
            output,
            "  Actions: {}",
            page.actions
                .iter()
                .map(|action| format!("{} ({})", action.label, action.command))
                .collect::<Vec<_>>()
                .join(" | ")
        );
    }
    if !page.kpis.is_empty() {
        let _ = writeln!(
            output,
            "  {}",
            page.kpis
                .iter()
                .map(|kpi| format!("{}: {} ({})", kpi.label, kpi.value, kpi.foot))
                .collect::<Vec<_>>()
                .join(" | ")
        );
    }
    for chart in &page.charts {
        render_chart(&mut output, chart);
    }
    for table in &page.tables {
        render_table(&mut output, table);
    }
    if let Some(detail) = &page.detail {
        let _ = writeln!(output, "  {}", detail.title);
        for (label, value) in &detail.fields {
            let _ = writeln!(
                output,
                "{}",
                format!("    {label}: {}", value.plain()).trim_end()
            );
        }
    }
    for finding in &page.findings {
        let _ = writeln!(
            output,
            "  FINDING: {} {}:",
            finding.items.len(),
            finding.title
        );
        for item in &finding.items {
            let _ = writeln!(output, "    {item}");
        }
    }
    output
}

/// How a form field becomes part of the command line.
#[derive(Clone, Debug, PartialEq)]
pub enum FieldArg {
    /// A positional argument, in the order of the form's arguments.
    Positional,
    /// A `--name=value` option.
    Option(&'static str),
}

/// What a form field accepts.
#[derive(Clone, Debug, PartialEq)]
pub enum FieldKind {
    Text,
    /// One of these (value, label) pairs.
    Choice(Vec<(String, String)>),
    /// Picked by its icon. With `free`, the icons only fill in a text that can be changed
    /// or typed from scratch; otherwise one of the offered values must be picked.
    Pick {
        options: Vec<PickOption>,
        free: bool,
    },
}

/// One icon of a `Pick` field.
#[derive(Clone, Debug, PartialEq)]
pub struct PickOption {
    pub value: &'static str,
    /// The word under the icon.
    pub label: &'static str,
    /// The icon's name in `icons`.
    pub icon: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FormField {
    pub label: String,
    pub arg: FieldArg,
    pub kind: FieldKind,
    pub default: String,
    pub required: bool,
}

impl FormField {
    /// A field that takes a date: the window and the browser offer a calendar for it. Its
    /// label says the shape the value has.
    pub fn is_date(&self) -> bool {
        matches!(self.kind, FieldKind::Text) && self.label.contains("YYYY-MM-DD")
    }

    /// A field that takes the path of a file on this computer: the window offers a button to
    /// choose it; the browser (no scripts) takes the path typed.
    pub fn is_file(&self) -> bool {
        matches!(self.kind, FieldKind::Text)
            && self.label.contains("full path")
            && !self.is_folder()
    }

    /// A field that takes the path of a folder: the window offers a button to choose it.
    pub fn is_folder(&self) -> bool {
        matches!(self.kind, FieldKind::Text) && self.label.contains("full path of the folder")
    }
}

/// One part of a form's command line: a value already known (such as the centre object) or
/// a field the user fills in.
#[derive(Clone, Debug, PartialEq)]
pub enum FormArg {
    Fixed(String),
    Field(FormField),
}

/// Something that can be created or changed, as a form. Filling it in gives an ordinary
/// demo command, so it is journaled and audited exactly as when typed in the shell.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionForm {
    pub label: String,
    pub verb: String,
    pub args: Vec<FormArg>,
}

impl ActionForm {
    pub fn fields(&self) -> Vec<&FormField> {
        self.args
            .iter()
            .filter_map(|arg| match arg {
                FormArg::Field(field) => Some(field),
                FormArg::Fixed(_) => None,
            })
            .collect()
    }

    /// The command line for these field values (one per field, in order).
    /// What the button that confirms the form says: measuring is started, not saved.
    pub fn confirm_label(&self) -> &'static str {
        match self.verb.as_str() {
            "report" => return "Make the PDF",
            // Only asks who a thing is for, before it is made.
            "export" => return "Continue",
            verb if verb.starts_with("make-") => return "Make",
            _ => {}
        }
        if self.verb == MEASURE_VERB || starts_a_study(&self.verb) {
            "Start"
        } else {
            "Save"
        }
    }

    pub fn command_line(&self, values: &[String]) -> Result<String, String> {
        let fields = self.fields();
        if values.len() != fields.len() {
            return Err(format!("{} needs {} values", self.label, fields.len()));
        }
        let mut positional = vec![self.verb.clone()];
        let mut options = Vec::new();
        let mut values = values.iter();
        for arg in &self.args {
            let field = match arg {
                FormArg::Fixed(value) => {
                    positional.push(quote_arg(value)?);
                    continue;
                }
                FormArg::Field(field) => field,
            };
            let mut value = values.next().map(|value| value.trim()).unwrap_or_default();
            // In a correction, a field that said something and is emptied takes it away.
            let correcting = matches!(self.verb.as_str(), "set-record" | "set-catalog-failure");
            if value.is_empty() && correcting && !field.default.is_empty() {
                value = "-";
            }
            if value.is_empty() {
                if field.required {
                    return Err(format!("{} is required", field.label));
                }
                continue;
            }
            let offered = match &field.kind {
                FieldKind::Choice(choices) => choices.iter().any(|(choice, _)| choice == value),
                FieldKind::Pick {
                    options,
                    free: false,
                } => options.iter().any(|option| option.value == value),
                FieldKind::Text | FieldKind::Pick { free: true, .. } => true,
            };
            if !offered && !(correcting && value == "-") {
                return Err(format!("{} must be one of the offered values", field.label));
            }
            match field.arg {
                FieldArg::Positional => positional.push(quote_arg(value)?),
                FieldArg::Option(name) => options.push(format!("--{name}={}", quote_arg(value)?)),
            }
        }
        positional.extend(options);
        Ok(positional.join(" "))
    }

    /// The command with `<label>` where a value is still needed, for text renderers.
    pub fn template(&self) -> String {
        let mut positional = vec![self.verb.clone()];
        let mut options = Vec::new();
        for arg in &self.args {
            match arg {
                FormArg::Fixed(value) => positional.push(value.clone()),
                FormArg::Field(field) => {
                    let shown = if field.default.is_empty() {
                        format!(
                            "<{}>",
                            field
                                .label
                                .split(" (")
                                .next()
                                .unwrap_or_default()
                                .to_lowercase()
                                .replace(' ', "-")
                        )
                    } else {
                        field.default.clone()
                    };
                    match field.arg {
                        FieldArg::Positional => positional.push(shown),
                        FieldArg::Option(name) if field.required || !field.default.is_empty() => {
                            options.push(format!("--{name}={shown}"))
                        }
                        FieldArg::Option(_) => {}
                    }
                }
            }
        }
        positional.extend(options);
        positional.join(" ")
    }
}

/// Quotes one argument for the demo command line, which groups words with double quotes
/// and has no escape character.
fn quote_arg(value: &str) -> Result<String, String> {
    if value.contains('"') {
        return Err("values cannot contain double quotes".to_owned());
    }
    Ok(if value.is_empty() || value.contains(char::is_whitespace) {
        format!("\"{value}\"")
    } else {
        value.to_owned()
    })
}

/// A related object in an object card.
#[derive(Clone, Debug, PartialEq)]
pub struct RelationLine {
    /// `up` (this object references it) or `down` (it references this object).
    pub direction: String,
    pub relation: String,
    pub id: String,
    pub object_type: String,
    pub title: String,
}

/// One recorded state of an object.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineEvent {
    pub position: u64,
    pub layer: String,
    pub object_id: String,
    pub object_type: String,
    pub version: u64,
    pub command: String,
}

/// The context panel for one object: properties, relations, permitted actions, history.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectCard {
    pub id: String,
    pub object_type: String,
    pub title: String,
    pub status: Option<Cell>,
    pub properties: Vec<(String, Cell)>,
    pub relations: Vec<RelationLine>,
    pub actions: Vec<ActionForm>,
    /// Newest first.
    pub history: Vec<TimelineEvent>,
}

/// The verb of the button that opens the measuring sheet: not a command of its own.
pub const MEASURE_VERB: &str = "measure";
/// The verb of the form that starts a measured gage study. Like "measure" it is not a
/// command: what is recorded at the end is `add-msa-study`.
pub const MEASURE_STUDY_VERB: &str = "measure-study";
/// The same for a type 1 study, which records `add-type1-study`.
pub const MEASURE_TYPE1_VERB: &str = "measure-type1";

/// And for an attribute agreement study, which records `add-attribute-study`.
pub const MEASURE_ATTRIBUTE_VERB: &str = "measure-attribute";

/// Whether the form of this verb starts a study that is measured reading by reading.
pub fn starts_a_study(verb: &str) -> bool {
    [
        MEASURE_STUDY_VERB,
        MEASURE_TYPE1_VERB,
        MEASURE_ATTRIBUTE_VERB,
    ]
    .contains(&verb)
}

/// One value already recorded.
#[derive(Clone, Debug, PartialEq)]
pub struct MeasuredLine {
    /// Which value of the characteristic it is: 1 is the first.
    pub number: u64,
    pub value: String,
    /// Whether it meets the requirement; `None` when the requirement does not say.
    pub within: Option<bool>,
    pub gauge: String,
    pub date: String,
    /// The part, batch or order it was measured on; empty when not said.
    pub sample: String,
    /// Why it is not counted, when it was marked wrong.
    pub wrong: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MeasureSheet {
    pub assignment: String,
    /// The characteristic and the element it is measured on.
    pub title: String,
    pub requirement: String,
    pub unit: String,
    /// The measuring equipment to choose from, as (identity, label).
    pub gauges: Vec<(String, String)>,
    /// The gauge to start with: the one of the latest value, else the one a control names.
    pub gauge: Option<String>,
    /// The latest values, the newest first.
    pub lines: Vec<MeasuredLine>,
}

impl MeasureSheet {
    /// The requirement with its unit, which is not said twice when the text already ends
    /// with it.
    pub fn required(&self) -> String {
        let (requirement, unit) = (self.requirement.trim(), self.unit.trim());
        if unit.is_empty() || requirement.to_lowercase().ends_with(&unit.to_lowercase()) {
            requirement.to_owned()
        } else {
            format!("{requirement} {unit}")
        }
    }
}

impl MeasuredLine {
    /// Whether the value meets the requirement, in a word, and the colour of the word.
    pub fn verdict(&self) -> (String, &'static str) {
        match (&self.wrong, self.within) {
            (Some(reason), _) => (format!("wrong: {reason}"), "#667"),
            (None, Some(true)) => ("yes".to_owned(), "#1f7a3d"),
            (None, Some(false)) => ("NO".to_owned(), "#be2d2d"),
            (None, None) => ("-".to_owned(), "#667"),
        }
    }
}

/// The areas of the easy view, in the order of its buttons: (id, label). The first is the
/// risk list that was the whole easy view before; the others are the pages of that name.
pub const EASY_AREAS: [(&str, &str); 10] = [
    ("home", "Home"),
    ("risks", "Risks"),
    ("operations", "Machines"),
    ("production", "Production"),
    ("maintenance", "Maintenance"),
    ("kpi", "KPIs"),
    ("spc", "SPC"),
    ("msa", "MSA"),
    ("claims", "Claims"),
    ("activity", "Activity"),
];

/// One button of the easy view.
#[derive(Clone, Debug, PartialEq)]
pub struct EasyButton {
    pub label: &'static str,
    /// What the button asks for; `None` when it does not apply to the selected line.
    pub form: Option<ActionForm>,
    /// The next step for the selected line.
    pub suggested: bool,
}

/// The easy view: one list of risks with what prevents and detects them, the selected line
/// in plain words, and one button per task.
#[derive(Clone, Debug, PartialEq)]
pub struct Worksheet {
    pub hint: String,
    pub table: Table,
    /// The record id of the selected row.
    pub selected: Option<String>,
    pub detail: Option<DetailPanel>,
    pub buttons: Vec<EasyButton>,
    /// Charts of the selected line, drawn between the list and the buttons.
    pub charts: Vec<Chart>,
}

/// Draws the easy view as text.
pub fn render_worksheet_text(worksheet: &Worksheet) -> String {
    let mut output = format!("Risks and controls\n  {}\n", worksheet.hint);
    render_table(&mut output, &worksheet.table);
    if let (Some(detail), Some(selected)) = (&worksheet.detail, &worksheet.selected) {
        let _ = writeln!(output, "  {} {selected}", detail.title);
        for (label, value) in &detail.fields {
            let _ = writeln!(output, "    {label}: {}", value.plain());
        }
    }
    let _ = writeln!(output, "  Can do here:");
    for button in &worksheet.buttons {
        if let Some(form) = &button.form {
            let next = if button.suggested { " (next step)" } else { "" };
            let _ = writeln!(output, "    {}{next}: {}", button.label, form.template());
        }
    }
    output
}

/// One semantic layer of an object workspace (PRS-000 Section 26).
#[derive(Clone, Debug, PartialEq)]
pub struct LayerTab {
    pub id: &'static str,
    pub title: &'static str,
    /// Objects (or, for History, entries) in this layer that are connected to the centre.
    pub count: usize,
    /// False when the demo has no content for this layer yet.
    pub available: bool,
}

/// One step of the digital thread from the top of the structure down to the centre object.
#[derive(Clone, Debug, PartialEq)]
pub struct ThreadStep {
    pub id: String,
    pub title: String,
}

/// An object workspace: one object in the centre (object), its direct links and the path
/// to it (context), the layers it has (layer), the active layer reduced to what is
/// connected to the centre (isolate), and one selected object's fields (inspect).
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectWorkspace {
    pub object_id: String,
    pub object_type: String,
    pub title: String,
    /// The point in time shown, when it is not the current state.
    pub as_of: Option<String>,
    pub thread: Vec<ThreadStep>,
    pub context: Table,
    pub layers: Vec<LayerTab>,
    pub active_layer: &'static str,
    /// The active layer's content, drawn like a page.
    pub layer: Page,
    /// What can be created or changed from the centre object, as forms.
    pub actions: Vec<ActionForm>,
    /// Every recorded state of the centre and of what is connected below it, oldest first.
    pub timeline: Vec<TimelineEvent>,
}

/// Draws an object workspace as text: the centre, the thread, the layer tabs, the context
/// and the active layer.
pub fn render_workspace_text(workspace: &ObjectWorkspace) -> String {
    let mut output = format!(
        "Workspace: {} ({} {})\n",
        workspace.title, workspace.object_type, workspace.object_id
    );
    if let Some(at) = &workspace.as_of {
        let _ = writeln!(output, "  State as of {at}");
    }
    let _ = writeln!(
        output,
        "  Thread: {}",
        workspace
            .thread
            .iter()
            .map(|step| format!("{} {}", step.id, step.title))
            .collect::<Vec<_>>()
            .join(" > ")
    );
    let tab = |layer: &LayerTab| {
        let text = format!("{} ({})", layer.title, layer.count);
        if layer.id == workspace.active_layer {
            format!("*{text}*")
        } else {
            text
        }
    };
    let _ = writeln!(
        output,
        "  Layers: {}",
        workspace
            .layers
            .iter()
            .filter(|layer| layer.available)
            .map(tab)
            .collect::<Vec<_>>()
            .join(" | ")
    );
    let missing = workspace
        .layers
        .iter()
        .filter(|layer| !layer.available)
        .map(|layer| layer.title)
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        let _ = writeln!(
            output,
            "  No content in the demo yet: {}",
            missing.join(", ")
        );
    }
    if !workspace.actions.is_empty() {
        let _ = writeln!(output, "  Can do here:");
        for action in &workspace.actions {
            let _ = writeln!(output, "    {}: {}", action.label, action.template());
        }
    }
    render_table(&mut output, &workspace.context);
    output.push_str(&render_text(&workspace.layer));
    output
}

fn render_table(output: &mut String, table: &Table) {
    let _ = writeln!(output, "  {}", table.title);
    if table.rows.is_empty() {
        output.push_str("    (none)\n");
        return;
    }
    let texts = table
        .rows
        .iter()
        .map(|row| row.cells.iter().map(Cell::plain).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let widths = table
        .columns
        .iter()
        .enumerate()
        .map(|(index, title)| {
            texts
                .iter()
                .filter_map(|cells| cells.get(index))
                .map(|text| text.chars().count())
                .chain([title.chars().count()])
                .max()
                .unwrap_or(0)
        })
        .collect::<Vec<_>>();
    let line = |cells: &[String]| {
        let joined = cells
            .iter()
            .zip(&widths)
            .map(|(cell, width)| format!("{cell:<width$}"))
            .collect::<Vec<_>>()
            .join("  ");
        format!("    {}\n", joined.trim_end())
    };
    output.push_str(&line(&table.columns));
    for cells in &texts {
        output.push_str(&line(cells));
    }
}

/// Where a link in an HTML page leads: an object to centre on, with an optional layer and
/// selection. The renderer that serves the pages decides what URL that becomes.
pub type HtmlHref<'a> = &'a dyn Fn(&str, Option<&str>, Option<&str>) -> String;

fn html_escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn tone_css(tone: Tone) -> &'static str {
    match tone {
        Tone::Red => "#be2d2d",
        Tone::Orange => "#d27814",
        Tone::Green => "#238c46",
        Tone::Blue => "#2d5faf",
    }
}

const HTML_STYLE: &str = ":root{--bg:#12161c;--panel:#1a2029;--panel2:#212a35;--panel3:#28323f;--line:#2c3745;--line2:#374556;--text:#dfe6ee;--muted:#8b98a8;--muted2:#6b7684;--accent:#4ea3c9;--accentdim:#2f6a86;--ok:#4bb377;--warn:#d9a441;--bad:#d15b5b;--picked:#24384a;--warnbg:#2b2417;--okbg:#17261f;--badbg:#2a1b1d}\
body{font-family:system-ui,-apple-system,'Segoe UI',Roboto,sans-serif;margin:0;color:var(--text);background:var(--bg);font-size:14px;line-height:1.45}\
a{color:var(--accent)}\
header{background:linear-gradient(180deg,var(--panel2),var(--panel));border-bottom:1px solid var(--line);color:var(--text);padding:10px 18px}header a{color:var(--accent);text-decoration:none}header a:hover{text-decoration:underline}\
main{padding:16px 18px}h1{font-size:19px;font-weight:650;margin:6px 0}h2{font-size:14px;font-weight:600;margin:18px 0 6px;color:var(--text)}\
.muted{color:var(--muted)}.thread a{margin-right:4px}\
.tabs a,.tabs span{display:inline-block;padding:4px 10px;margin:2px;border:1px solid var(--line2);border-radius:6px;text-decoration:none;color:var(--text);background:var(--panel3)}\
.tabs .on{background:var(--accentdim);color:#fff;border-color:var(--accent)}.tabs .off{color:var(--muted2)}\
table{border-collapse:collapse;background:var(--panel);margin-bottom:8px;border:1px solid var(--line)}\
td,th{border-bottom:1px solid var(--line);padding:6px 12px;text-align:left;font-size:13px}\
th{background:var(--panel2);color:var(--muted);font-weight:600}\
.pill{color:#fff;border-radius:9px;padding:1px 8px;font-size:12px;white-space:nowrap}.nw{white-space:nowrap}\
.kpi{display:inline-block;min-width:150px;background:var(--panel);border:1px solid var(--line);border-radius:10px;padding:10px 14px;margin:0 10px 10px 0;vertical-align:top}\
.kpi b{font-size:24px;font-weight:680;display:block;margin-top:2px}.cols{display:flex;gap:24px;flex-wrap:wrap}.finding{color:var(--bad)}\
.btn,button{display:inline-block;padding:5px 12px;margin:2px;border:1px solid var(--line2);border-radius:6px;background:var(--panel3);color:var(--text);text-decoration:none;font:inherit;cursor:pointer}\
.btn:hover,button:hover{border-color:var(--accent);background:var(--accentdim);color:#fff}form.inline{display:inline}\
details.menu{display:inline-block;margin-left:14px;vertical-align:middle}details.menu[open]{display:block;margin:8px 0}form.find{margin-left:10px;vertical-align:middle}\
form.find input{padding:5px 9px;border:1px solid var(--line);border-radius:6px;font:inherit;background:var(--bg);color:var(--text)}details.menu>summary{cursor:pointer;border:1px solid var(--line2);border-radius:6px;padding:1px 10px}\
details.menu>div{display:flex;flex-wrap:wrap;gap:4px 18px;align-items:flex-start;background:var(--panel2);color:var(--text);border:1px solid var(--line2);border-radius:10px;padding:10px 14px;margin-top:8px;max-width:94vw;max-height:75vh;overflow:auto}\
details.menu section{min-width:190px}details.menu h3{font-size:12px;margin:6px 0 2px;color:var(--muted2)}details.menu section a{display:block;color:var(--text);text-decoration:none;font-size:13px;padding:1px 0}details.menu section a:hover{text-decoration:underline}details.menu section details>summary{cursor:pointer;font-size:13px}details.menu section details>a{padding-left:14px}\
.notice{padding:8px 12px;border-radius:6px;white-space:pre-wrap;border:1px solid var(--ok);background:var(--okbg)}.notice.bad{border-color:var(--bad);background:var(--badbg)}\
label.inline{display:inline}label.level{font-weight:400;max-width:900px}.areas .btn,.tasks .btn{padding:7px 14px}.areas img,.tasks img{vertical-align:middle}\
.btn.on{background:var(--accentdim);border-color:var(--accent);color:#fff;font-weight:600}.btn.off{color:var(--muted2);border-color:var(--line);cursor:default;background:transparent}.btn.off:hover{background:transparent;color:var(--muted2);border-color:var(--line)}\
tr.picked td{background:var(--picked)}tr:hover td{background:var(--panel2)}form.past{background:var(--warnbg);border:1px solid var(--warn);border-radius:6px;padding:6px 10px;margin:6px 0}form.past input{width:6em;font:inherit}\
svg{background:#fff;border-radius:6px;max-width:100%}\
nav.side{display:none}nav.side h3{font-size:11px;letter-spacing:.3px;text-transform:uppercase;margin:14px 0 3px;color:var(--muted2)}nav.side a{display:block;color:var(--muted);text-decoration:none;font-size:13px;padding:5px 8px;border-radius:6px}nav.side a:hover{background:var(--panel2);color:var(--text)}nav.side details>summary{cursor:pointer;font-size:13px;padding:5px 8px;color:var(--muted)}nav.side details>a{padding-left:20px}\
@media(min-width:1000px){.shell{display:flex;align-items:flex-start}nav.side{display:block;flex:0 0 232px;position:sticky;top:0;height:calc(100vh - 46px);overflow:auto;background:var(--panel);border-right:1px solid var(--line);padding:6px 8px 20px}.shell>main{flex:1;min-width:0}header.full details.menu{display:none}.cols.ws{flex-wrap:nowrap;flex-direction:row-reverse}.cols.ws>div:first-child{flex:0 0 300px}.cols.ws>div:last-child{flex:1;min-width:0}}\
div.term{position:sticky;bottom:0;background:var(--panel);border-top:1px solid var(--line2);padding:4px 12px 6px;margin:12px -18px 0}div.term form{margin:0}div.term b{font-size:12px;color:var(--muted);margin-right:8px}\
div.timeline{margin:12px 0;font-size:12px;background:var(--panel);border:1px solid var(--line);border-radius:10px;padding:2px 12px}div.timeline>div{display:flex;flex-wrap:wrap;gap:6px;padding:6px 0}a.dot{width:12px;height:12px;border-radius:50%;display:inline-block}a.dot.now{outline:2px solid var(--warn);outline-offset:2px}\
form.find-list{margin:8px 0}form.find-list input[name=text]{min-width:260px}label{display:block;margin:8px 0 2px;font-weight:600}\
input:not([type]),input[type=text],input[type=password],input[type=search],input[type=number],input[type=date],textarea,select{padding:5px 8px;min-width:320px;font:inherit;background:var(--bg);color:var(--text);border:1px solid var(--line2);border-radius:6px}input:focus,select:focus{outline:none;border-color:var(--accent)}.cmd input[type=text],.cmd input[type=password]{min-width:520px}\
header{display:flex;flex-wrap:wrap;align-items:center;gap:8px 14px;min-height:46px;padding:8px 18px}header .brand{display:flex;align-items:center;gap:8px}header .brand b{font-size:15px}header form.find{margin:0 auto}header form.find input{min-width:300px}header .acts{display:flex;gap:6px;margin-left:auto}header .acts a{padding:5px 11px;border:1px solid var(--line2);border-radius:6px;background:var(--panel3);color:var(--text)}header .acts a:hover{border-color:var(--accent);text-decoration:none}header details.menu{margin:0}\
h2.title{font-size:20px;font-weight:650;margin:2px 0 2px}.kpis{display:grid;grid-template-columns:repeat(auto-fill,minmax(180px,1fr));gap:12px;margin:12px 0}.kpis .kpi{margin:0;min-width:0;display:block;padding:14px}.kpis .kpi b{font-size:28px}\
.bar{display:flex;flex-wrap:wrap;align-items:center;gap:2px 10px;margin:10px 0 14px}.bar p{margin:0}.bar form{margin:0}.bar label{display:inline;margin:0 6px 0 0}.bar input:not([type]),.bar input[type=text]{min-width:200px}\
.work{display:block}.content{min-width:0}section.card{background:var(--panel);border:1px solid var(--line);border-radius:10px;margin:0 0 16px;overflow:hidden}.ch{display:flex;align-items:center;gap:8px;padding:10px 14px;border-bottom:1px solid var(--line)}.ch h2{margin:0}.ch .n{margin-left:auto;color:var(--muted2);font-size:12px;border:1px solid var(--line);border-radius:10px;padding:0 8px}section.card .scroll{overflow-x:auto}section.card table{border:0;margin:0;width:100%}section.card td,section.card th{padding:8px 14px}section.card>p{padding:0 14px}\
aside.context{background:var(--panel);border:1px solid var(--line);border-radius:10px;padding:12px 14px;margin:0 0 16px}aside.context h3{margin:0 0 6px;font-size:12px;color:var(--muted);font-weight:600}aside.context h2{margin:4px 0 8px}aside.context table{width:100%;border:0;background:transparent}aside.context th{background:transparent;width:40%}aside.context td{word-break:break-word}\
@media(min-width:1280px){.work{display:grid;grid-template-columns:minmax(0,1fr) 300px;gap:16px;align-items:start}aside.context{position:sticky;top:8px;max-height:calc(100vh - 80px);overflow:auto}}\
nav.side a.on{background:var(--panel3);color:var(--text);box-shadow:inset 2px 0 0 var(--accent)}\
details.drop{position:relative;display:inline-block}details.drop>summary{cursor:pointer;list-style:none;padding:5px 11px;border:1px solid var(--line2);border-radius:6px;background:var(--panel3)}details.drop>summary::after{content:' \\25BE';color:var(--muted)}details.drop>summary:hover{border-color:var(--accent)}\
details.drop>div{position:absolute;right:0;top:calc(100% + 4px);z-index:30;min-width:220px;background:var(--panel);border:1px solid var(--line2);border-radius:8px;padding:5px;box-shadow:0 10px 30px rgba(0,0,0,.25)}header .acts details.drop>div a,details.drop>div button{display:block;width:100%;text-align:left;margin:0;padding:7px 10px;border:0;border-radius:5px;background:transparent;color:var(--text);box-sizing:border-box}header .acts details.drop>div a:hover,details.drop>div button:hover{background:var(--panel3);color:var(--text)}details.drop form{margin:0}\
.charts{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(420px,100%),1fr));gap:16px;margin:0 0 16px}section.chart{margin:0;padding:0 12px 12px}section.chart h3{margin:10px 2px}section.chart svg{display:block;width:100%;height:auto;border-radius:6px}\
nav.screens{display:flex;flex-wrap:wrap;gap:2px;padding:4px 14px;background:var(--panel);border-bottom:1px solid var(--line)}nav.screens a{padding:5px 12px;border-radius:6px;color:var(--muted);text-decoration:none;font-size:13px}nav.screens a:hover{background:var(--panel2);color:var(--text)}nav.screens a.on{background:var(--accentdim);color:#fff}\
:root{color-scheme:dark}:root.theme-light{color-scheme:light;--bg:#f3f5f8;--panel:#ffffff;--panel2:#eef2f6;--panel3:#e6ecf2;--line:#d5dde6;--line2:#bfcad6;--text:#1b2531;--muted:#4f5d6e;--muted2:#6a7887;--accent:#1c6a9e;--accentdim:#2a7ab0;--ok:#1f7d49;--warn:#96630a;--bad:#b83737;--picked:#d7e9f7;--warnbg:#fdf3da;--okbg:#e6f4ec;--badbg:#fbe8e8}@media (prefers-color-scheme:light){:root:not(.theme-dark){color-scheme:light;--bg:#f3f5f8;--panel:#ffffff;--panel2:#eef2f6;--panel3:#e6ecf2;--line:#d5dde6;--line2:#bfcad6;--text:#1b2531;--muted:#4f5d6e;--muted2:#6a7887;--accent:#1c6a9e;--accentdim:#2a7ab0;--ok:#1f7d49;--warn:#96630a;--bad:#b83737;--picked:#d7e9f7;--warnbg:#fdf3da;--okbg:#e6f4ec;--badbg:#fbe8e8}}";

/// A table cell. An identity or a date is one word and is not broken at its hyphens.
fn html_td(cell: &Cell, inner: &str) -> String {
    let word = cell.plain_word();
    if word {
        format!("<td class=\"nw\">{inner}</td>")
    } else {
        format!("<td>{inner}</td>")
    }
}

fn html_link(url: &str, text: &str) -> String {
    format!("<a href=\"{}\">{}</a>", html_escape(url), html_escape(text))
}

fn html_cell(cell: &Cell, href: HtmlHref) -> String {
    match cell {
        Cell::Text(text) => html_escape(text),
        Cell::Link(id) => html_link(&href(id, None, None), id),
        Cell::Pill(text, tone) => format!(
            "<span class=\"pill\" style=\"background:{}\">{}</span>",
            tone_css(*tone),
            html_escape(text)
        ),
    }
}

/// A table; `row_href` turns a row's record id into the link its first cell follows.
fn html_table(table: &Table, href: HtmlHref, row_href: &dyn Fn(&str) -> String) -> String {
    let mut output = format!(
        "<section class=\"card\"><div class=\"ch\"><h2>{}</h2><span class=\"n\">{}</span></div>",
        html_escape(&table.title),
        table.rows.len()
    );
    if table.rows.is_empty() {
        output.push_str("<p class=\"muted\">(none)</p></section>");
        return output;
    }
    output.push_str("<div class=\"scroll\"><table><tr>");
    for column in &table.columns {
        let _ = write!(output, "<th>{}</th>", html_escape(column));
    }
    output.push_str("</tr>");
    for row in &table.rows {
        output.push_str("<tr>");
        // A row that stands for a part of something (`thing~lane`, `thing@event`) is picked in
        // the window by clicking it; here its first words are the link that does the same.
        let pick = (row.id.contains('~') || row.id.contains('@'))
            .then(|| {
                row.cells
                    .iter()
                    .position(|cell| matches!(cell, Cell::Text(text) if !text.is_empty()))
            })
            .flatten();
        for (index, cell) in row.cells.iter().enumerate() {
            // The link that names the row itself does what picking the row does.
            let text = match cell {
                // The row says which page it leads to; the link does it.
                Cell::Text(text) if crate::actions::page_link(text).is_some() => {
                    html_link(&row_href(&row.id), "Open")
                }
                Cell::Text(text) if pick == Some(index) => html_link(&row_href(&row.id), text),
                Cell::Link(id) if index == 0 || *id == row.id => html_link(&row_href(id), id),
                _ => html_cell(cell, href),
            };
            output.push_str(&html_td(cell, &text));
        }
        output.push_str("</tr>");
    }
    output.push_str("</table></div></section>");
    output
}

fn html_document(title: &str, home: &str, body: &str) -> String {
    html_shell(title, home, body, true)
}

/// The page as the window's full view lays it out (the menu beside the page on a wide screen),
/// or, with `side` false, as its easy view does (no menu: the areas are on the page).
fn html_shell(title: &str, home: &str, body: &str, side: bool) -> String {
    let logo = crate::brand::logo_data_uri();
    let view = if side {
        html_link(&format!("{home}e/home/-"), "Simple view")
    } else {
        html_link(&format!("{home}p/home/-"), "Full view")
    };
    format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>{}</title>\
         <link rel=\"icon\" href=\"{logo}\"><style>{HTML_STYLE}</style></head><body><header class=\"{}\">\
         <span class=\"brand\"><img src=\"{logo}\" alt=\"Open-EQMS logo\" width=\"24\" height=\"24\"> \
         <b>Open-EQMS</b> <span class=\"muted\">object workspace, HTML view</span></span>\
         <span class=\"acts\">{}{}{}{}{}{}</span>{}</header>{}\
         <div class=\"shell\">{}<main>{body}</main></div></body></html>",
        html_escape(title),
        if side { "full" } else { "easy" },
        html_link(&format!("{home}p/home/-"), "Home"),
        html_link(home, "Objects"),
        view,
        html_link(&format!("{home}settings"), "Settings"),
        html_link(&format!("{home}p/guidelines/-"), "Guide"),
        html_dropdowns(home),
        format_args!(
            "{}{}",
            if side { html_menu(home) } else { String::new() },
            html_search(home)
        ),
        if side { html_tabs(home) } else { String::new() },
        if side { html_side_menu(home) } else { String::new() }
    )
}

/// The screens most often looked at, as a row of tabs under the header.
const MAIN_SCREENS: [(&str, &str); 9] = [
    ("home", "Command center"),
    ("dashboard", "Dashboard"),
    ("kpi", "KPIs"),
    ("duedates", "Due"),
    ("riskmatrix", "Risk matrix"),
    ("processflow", "Process flow"),
    ("spc", "SPC"),
    ("claims", "Claims"),
    ("documents", "Documents"),
];

/// What can be recorded from anywhere: the words and the form of the dashboard they open.
const QUICK_NEW: [(&str, &str); 5] = [
    ("Claim", "add-claim"),
    ("Nonconformity", "add-record_nonconformity"),
    ("CAPA", "add-record_capa"),
    ("Audit", "add-record_audit"),
    ("Project", "add-record_project"),
];

/// The place a choice of theme comes back to; the server puts it in.
pub const THEME_BACK: &str = "__THEME_BACK__";

fn server_root(home: &str) -> String {
    let token = home
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or_default();
    format!("/{token}")
}

/// The menus that fold out of the header: what to record, what to take out and how it looks.
/// Folding out needs no script.
fn html_dropdowns(home: &str) -> String {
    let root = html_escape(&server_root(home));
    // What is recorded is recorded now, also from a page that shows a past state.
    let now = format!("{}/now/", server_root(home));
    let mut new = String::new();
    for (label, verb) in QUICK_NEW {
        new.push_str(&html_link(&format!("{now}f/dashboard/-/{verb}"), label));
    }
    let take = [
        ("report/management/all", "Management report (PDF)"),
        ("report/slides/all", "Slides (PDF)"),
        ("export", "Download the container"),
        ("export-html", "Everything as one HTML file"),
        ("journal", "Download the journal"),
        ("connections", "Connections"),
    ]
    .into_iter()
    .map(|(path, label)| html_link(&format!("{}/{path}", server_root(home)), label))
    .collect::<String>();
    format!(
        "<details class=\"drop\" name=\"drop\"><summary>New</summary><div>{new}</div></details>\
         <details class=\"drop\" name=\"drop\"><summary>Container</summary><div>{take}</div></details>\
         <details class=\"drop\" name=\"drop\"><summary>Theme</summary><div>\
         <form method=\"post\" action=\"{root}/theme\"><input type=\"hidden\" name=\"back\" value=\"{THEME_BACK}\">\
         <button name=\"theme\" value=\"light\">Light</button><button name=\"theme\" value=\"dark\">Dark</button>\
         <button name=\"theme\" value=\"auto\">As the computer</button></form></div></details>"
    )
}

fn html_tabs(home: &str) -> String {
    let tabs = MAIN_SCREENS
        .iter()
        .map(|(id, label)| html_link(&format!("{home}p/{id}/-"), label))
        .collect::<String>();
    format!("<nav class=\"screens\" aria-label=\"Screens\">{tabs}</nav>")
}

/// The window's Search box: a form to the server's own address.
fn html_search(home: &str) -> String {
    let token = home
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or_default();
    format!(
        "<form class=\"inline find\" method=\"post\" action=\"/{}/search\">\
         <input name=\"text\" placeholder=\"identity or exact name\" aria-label=\"Search\" required> \
         <button>Search</button></form>",
        html_escape(token)
    )
}

/// The menu of the window as links, folded away: it opens with a click and needs no script.
fn html_menu(home: &str) -> String {
    let mut output = String::from("<details class=\"menu\"><summary>Menu</summary><div>");
    output.push_str(&menu_sections(home));
    output.push_str("</div></details>");
    output
}

/// The menu as the window shows it: always open, beside the page, on a wide screen.
fn html_side_menu(home: &str) -> String {
    format!(
        "<nav class=\"side\" aria-label=\"Menu\">{}</nav>",
        menu_sections(home)
    )
}

fn menu_sections(home: &str) -> String {
    let mut output = String::new();
    for section in navigation() {
        let _ = write!(output, "<section><h3>{}</h3>", html_escape(section.title));
        for (area, items) in section.areas() {
            // An area of one page is that page; a longer one folds out.
            let long = items.len() > 1;
            if long {
                let _ = write!(output, "<details><summary>{}</summary>", html_escape(area));
            }
            for item in items.iter().filter(|item| item.available) {
                let shown = if long { item.title } else { area };
                output.push_str(&html_link(&format!("{home}p/{}/-", item.id), shown));
            }
            if long {
                output.push_str("</details>");
            }
        }
        output.push_str("</section>");
    }
    output
}

/// The first page of a menu area, by its name.
pub fn area_page(area: &str) -> Option<String> {
    navigation().iter().find_map(|section| {
        section
            .areas()
            .into_iter()
            .find(|(title, _)| *title == area)
            .and_then(|(title, items)| {
                let first = items.iter().find(|item| item.available).map(|item| item.id);
                area_home(title, items.iter().map(|item| item.id)).or(first)
            })
            .map(str::to_owned)
    })
}

/// The areas that open on a page other than their first entry: the one that gathers what the
/// area has the most of.
const AREA_HOMES: [(&str, &str); 8] = [
    ("Development & Design", "requirements"),
    ("Validations & Tests", "testresults"),
    ("QMS Management", "departmentdocs"),
    ("Compliance", "managementreview"),
    ("Education & Training", "training"),
    ("Logistics", "inventory"),
    ("Transport", "delivery"),
    ("Improvement & Knowledge", "pestel"),
];

/// The page an area opens on when it is not its first entry; `ids` are the entries of the area.
pub fn area_home<'a>(area: &str, mut ids: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let (_, page) = AREA_HOMES.iter().find(|(title, _)| *title == area)?;
    ids.find(|id| id == page)
}

/// A chart as an inline SVG (no script).
fn html_chart(chart: &Chart) -> String {
    const WIDTH: f64 = 640.0;
    const HEIGHT: f64 = 180.0;
    const LEFT: f64 = 56.0;
    const TOP: f64 = 8.0;
    let (low, high) = chart_range(chart);
    let scatter = chart.spread_across();
    let bottom = if chart.labels.is_empty() && scatter.is_none() {
        TOP
    } else {
        20.0
    };
    // A chart of bars keeps a line above the bars for its legend.
    let head = if chart.bars.is_empty() {
        TOP
    } else {
        TOP + 14.0
    };
    let y = |value: f64| head + (high - value) / (high - low) * (HEIGHT - head - bottom);
    let places = chart.places().max(1);
    let slot = (WIDTH - LEFT - 12.0) / places as f64;
    let x = |index: usize| {
        if let Some(places) = &scatter {
            LEFT + 6.0 + places[index] * (WIDTH - LEFT - 24.0)
        } else if chart.bars.is_empty() {
            let steps = chart.places().saturating_sub(1).max(1) as f64;
            LEFT + index as f64 / steps * (WIDTH - LEFT - 12.0)
        } else {
            LEFT + (index as f64 + 0.5) * slot
        }
    };
    let mut body = format!(
        "<h3>{}</h3><svg viewBox=\"0 0 {WIDTH} {HEIGHT}\" width=\"{WIDTH}\" height=\"{HEIGHT}\"          role=\"img\" aria-label=\"{}\" style=\"background:#fff;border:1px solid #ccd\">",
        html_escape(&chart.title),
        html_escape(&chart.title)
    );
    for line in &chart.lines {
        let _ = write!(
            body,
            "<line x1=\"{LEFT}\" x2=\"{}\" y1=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\"              stroke-dasharray=\"{}\"/><text x=\"2\" y=\"{:.1}\" font-size=\"10\" fill=\"{}\">{} {}</text>",
            WIDTH - 12.0,
            y(line.value),
            y(line.value),
            tone_css(line.tone),
            if line.tone == Tone::Red { "" } else { "4 3" },
            y(line.value) + 3.0,
            tone_css(line.tone),
            html_escape(&line.label),
            crate::spc_model::figure(line.value)
        );
    }
    for (set, series) in chart.bars.iter().enumerate() {
        let width = slot * 0.8 / chart.bars.len() as f64;
        for (place, value) in series.values.iter().enumerate() {
            let left = LEFT + place as f64 * slot + slot * 0.1 + set as f64 * width;
            let (top, base) = (y(value.max(0.0)), y(0.0));
            let _ = write!(
                body,
                "<rect x=\"{left:.1}\" y=\"{top:.1}\" width=\"{width:.1}\" height=\"{:.1}\" fill=\"{}\"><title>{}: {}</title></rect>",
                (base - top).max(0.0),
                tone_css(series.tone),
                html_escape(&series.label),
                crate::spc_model::figure(*value)
            );
        }
    }
    if !chart.bars.is_empty() {
        // The highest value and zero at the side, and what each colour is.
        let most = chart
            .bars
            .iter()
            .flat_map(|series| series.values.iter().copied())
            .fold(0.0, f64::max);
        for value in [most, 0.0] {
            let _ = write!(
                body,
                "<text x=\"2\" y=\"{:.1}\" font-size=\"10\" fill=\"#555\">{}</text>",
                y(value) + 3.0,
                crate::spc_model::figure(value)
            );
        }
        let mut right = WIDTH - 12.0;
        for series in chart.bars.iter().rev() {
            right -= series.label.chars().count() as f64 * 6.0 + 22.0;
            let _ = write!(
                body,
                "<rect x=\"{right:.1}\" y=\"5\" width=\"9\" height=\"9\" fill=\"{}\"/>\
                 <text x=\"{:.1}\" y=\"13\" font-size=\"10\" fill=\"#555\">{}</text>",
                tone_css(series.tone),
                right + 12.0,
                html_escape(&series.label)
            );
        }
    }
    let every = places.div_ceil(12).max(1);
    for (place, label) in chart
        .labels
        .iter()
        .enumerate()
        .filter(|(place, _)| place % every == 0)
    {
        let _ = write!(
            body,
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"9\" text-anchor=\"middle\" fill=\"#555\">{}</text>",
            x(place),
            HEIGHT - 6.0,
            html_escape(label)
        );
    }
    if !chart.points.is_empty() {
        let path = chart
            .points
            .iter()
            .enumerate()
            .map(|(index, point)| format!("{:.1},{:.1}", x(index), y(*point)))
            .collect::<Vec<_>>()
            .join(" ");
        if let Some((left, right)) = chart.across_range() {
            // The least and the most across; the points of a scatter plot are not joined.
            for (at, anchor, value) in [(LEFT, "start", left), (WIDTH - 12.0, "end", right)] {
                let _ = write!(
                    body,
                    "<text x=\"{at}\" y=\"{}\" font-size=\"9\" text-anchor=\"{anchor}\" fill=\"#555\">{}</text>",
                    HEIGHT - 6.0,
                    crate::spc_model::figure(value)
                );
            }
        } else {
            let _ = write!(
                body,
                "<polyline points=\"{path}\" fill=\"none\" stroke=\"#1f4e79\" stroke-width=\"1.5\"/>"
            );
        }
        for (index, point) in chart.points.iter().enumerate() {
            let flagged = chart.flagged.contains(&index);
            let _ = write!(
                body,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{}\" fill=\"{}\"/>",
                x(index),
                y(*point),
                if flagged { 4.0 } else { 2.5 },
                if flagged { "#c0392b" } else { "#1f4e79" }
            );
            // A few points say their values: one point alone would tell nothing.
            if chart.points.len() <= FEW_POINTS {
                let _ = write!(
                    body,
                    "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" text-anchor=\"middle\" fill=\"#333\">{}</text>",
                    x(index),
                    (y(*point) - 6.0).max(9.0),
                    crate::spc_model::figure(*point)
                );
            }
        }
    }
    if let (false, Some(last)) = (chart.forecast.is_empty(), chart.points.last()) {
        let from = chart.points.len() - 1;
        let side = |pick: &dyn Fn(&crate::forecast::Expected) -> f64| {
            std::iter::once((from, *last))
                .chain(
                    chart
                        .forecast
                        .iter()
                        .enumerate()
                        .map(|(step, expected)| (from + 1 + step, pick(expected))),
                )
                .map(|(index, value)| format!("{:.1},{:.1}", x(index), y(value)))
                .collect::<Vec<_>>()
        };
        let mut area = side(&|expected| expected.high);
        area.extend(side(&|expected| expected.low).into_iter().rev());
        let _ = write!(
            body,
            "<polygon points=\"{}\" fill=\"#1f4e79\" fill-opacity=\"0.14\"><title>expected range, 95 %</title></polygon>\
             <polyline points=\"{}\" fill=\"none\" stroke=\"#1f4e79\" stroke-width=\"1.5\" stroke-dasharray=\"5 4\"/>",
            area.join(" "),
            side(&|expected| expected.value).join(" ")
        );
    }
    body.push_str("</svg>");
    body
}

/// A diagram as a picture; every box and word leads to its record.
fn html_drawing(title: &str, drawing: &Drawing, row_href: &dyn Fn(&str) -> String) -> String {
    let (width, height) = (drawing.width + 4.0, drawing.height + 4.0);
    let mut body = format!(
        "<h3>{}</h3><div style=\"overflow:auto\"><svg viewBox=\"-2 -2 {width} {height}\" width=\"{width}\" height=\"{height}\" role=\"img\" aria-label=\"{}\" style=\"background:#fff;border:1px solid #ccd;max-width:100%;height:auto\">",
        html_escape(title),
        html_escape(title)
    );
    for stroke in &drawing.strokes {
        let _ = write!(
            body,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#667\" stroke-width=\"{}\"/>",
            stroke.from.0,
            stroke.from.1,
            stroke.to.0,
            stroke.to.1,
            if stroke.heavy { "2.5" } else { "1" }
        );
    }
    for frame in &drawing.boxes {
        let _ = write!(
            body,
            "<a href=\"{}\"><title>{}</title><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{}\" height=\"{}\" rx=\"5\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1.5\"/>\
             <text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" text-anchor=\"middle\" font-weight=\"{}\" fill=\"#111\">{}</text></a>",
            html_escape(&row_href(&frame.id)),
            html_escape(&frame.full),
            frame.x,
            frame.y,
            frame.width,
            frame.height,
            if frame.head { "#eef2f8" } else { "#fff" },
            tone_css(frame.tone),
            frame.x + frame.width / 2.0,
            frame.y + frame.height / 2.0 + 4.0,
            if frame.head { "bold" } else { "normal" },
            html_escape(&frame.text)
        );
    }
    for word in &drawing.words {
        let _ = write!(
            body,
            "<a href=\"{}\"><title>{}</title><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" fill=\"#111\">{}</text></a>",
            html_escape(&row_href(&word.id)),
            html_escape(&word.full),
            word.x,
            word.y,
            html_escape(&word.text)
        );
    }
    body.push_str("</svg></div>");
    body
}

/// The graph as a picture; every box leads to its record.
fn html_graph(title: &str, graph: &Graph, row_href: &dyn Fn(&str) -> String) -> String {
    if let Some(drawing) = graph.drawing() {
        return html_drawing(title, &drawing, row_href);
    }
    const BOX: f64 = 190.0;
    const GAP: f64 = 56.0;
    const HIGH: f64 = 34.0;
    const BETWEEN: f64 = 10.0;
    let width = graph.columns() as f64 * (BOX + GAP) - GAP + 30.0;
    let height = graph.rows() as f64 * (HIGH + BETWEEN) + BETWEEN;
    let left = |node: &GraphNode| node.column as f64 * (BOX + GAP);
    let top = |node: &GraphNode| BETWEEN + node.row as f64 * (HIGH + BETWEEN);
    let mut body = format!(
        "<h3>{}</h3><div style=\"overflow:auto\"><svg viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" role=\"img\" aria-label=\"{}\" style=\"background:#fff;border:1px solid #ccd\">",
        html_escape(title),
        html_escape(title)
    );
    for &(a, b) in &graph.edges {
        let (Some(a), Some(b)) = (graph.nodes.get(a), graph.nodes.get(b)) else {
            continue;
        };
        let (a, b) = if a.column <= b.column { (a, b) } else { (b, a) };
        let middle = |node: &GraphNode| top(node) + HIGH / 2.0;
        // Within one column the line goes round by the right side.
        let _ = if a.column == b.column {
            let side = left(a) + BOX;
            write!(
                body,
                "<path d=\"M{side} {} C{} {} {} {} {side} {}\" fill=\"none\" stroke=\"#9aa\"/>",
                middle(a),
                side + 26.0,
                middle(a),
                side + 26.0,
                middle(b),
                middle(b)
            )
        } else {
            write!(
                body,
                "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#9aa\"/>",
                left(a) + BOX,
                middle(a),
                left(b),
                middle(b)
            )
        };
    }
    for node in &graph.nodes {
        let short = node.title.chars().take(30).collect::<String>();
        let _ = write!(
            body,
            "<a href=\"{}\"><rect x=\"{}\" y=\"{}\" width=\"{BOX}\" height=\"{HIGH}\" rx=\"5\" fill=\"#fff\" stroke=\"{}\" stroke-width=\"{}\"/>\
             <text x=\"{}\" y=\"{}\" font-size=\"11\" fill=\"#111\">{}</text>\
             <text x=\"{}\" y=\"{}\" font-size=\"9\" fill=\"#667\">{} {}</text><title>{}</title></a>",
            html_escape(&row_href(&node.id)),
            left(node),
            top(node),
            tone_css(node.tone),
            if node.column == 0 { 3 } else { 1 },
            left(node) + 6.0,
            top(node) + 14.0,
            html_escape(&short),
            left(node) + 6.0,
            top(node) + 27.0,
            html_escape(node.shown_id()),
            html_escape(&node.kind),
            html_escape(&node.title)
        );
    }
    body.push_str("</svg></div>");
    body
}

/// The body of a page for the single HTML file (`html_export`).
pub(crate) fn html_page_body_static(
    page: &Page,
    href: HtmlHref,
    row_href: &dyn Fn(&str) -> String,
) -> String {
    html_page_body(page, href, row_href)
}

/// Text made safe to put in HTML.
pub(crate) fn html_escape_text(text: &str) -> String {
    html_escape(text)
}

/// A page as the browser lays it out: title, figures, what it shows, and the picked record.
struct PageParts {
    head: String,
    figures: String,
    content: String,
    context: String,
}

fn html_page_body(page: &Page, href: HtmlHref, row_href: &dyn Fn(&str) -> String) -> String {
    let parts = html_page_parts(page, href, row_href);
    parts.head + &parts.figures + &parts.content + &parts.context
}

fn html_page_parts(page: &Page, href: HtmlHref, row_href: &dyn Fn(&str) -> String) -> PageParts {
    // The picture of the page in the owner's icon set, when it has one: as in the desktop.
    let picture = crate::pictures::page_picture(&page.id)
        .and_then(|name| crate::pictures::data_uri(&name))
        .map(|src| {
            format!("<img src=\"{src}\" alt=\"\" width=\"28\" height=\"28\" style=\"vertical-align:middle\"> ")
        })
        .unwrap_or_default();
    let head = format!(
        "<h2 class=\"title\">{picture}{}</h2><p class=\"muted\">{}</p>",
        html_escape(&page.title),
        html_escape(&page.description)
    );
    let mut figures = String::new();
    for kpi in &page.kpis {
        let _ = write!(
            figures,
            "<span class=\"kpi\">{}<b style=\"color:{}\">{}</b><span class=\"muted\">{}</span></span>",
            html_escape(&kpi.label),
            tone_css(kpi.tone),
            html_escape(&kpi.value),
            html_escape(&kpi.foot)
        );
    }
    if !figures.is_empty() {
        figures = format!("<div class=\"kpis\">{figures}</div>");
    }
    let mut body = String::new();
    let mut drawn = String::new();
    for chart in &page.charts {
        match &chart.graph {
            Some(graph) => body.push_str(&html_graph(&chart.title, graph, row_href)),
            None => {
                let _ = write!(
                    drawn,
                    "<section class=\"card chart\">{}</section>",
                    html_chart(chart)
                );
            }
        }
    }
    if !drawn.is_empty() {
        let _ = write!(body, "<div class=\"charts\">{drawn}</div>");
    }
    for table in &page.tables {
        body.push_str(&html_table(table, href, row_href));
    }
    let mut context = String::new();
    if let Some(detail) = &page.detail {
        let _ = write!(context, "<h2>{}</h2><table>", html_escape(&detail.title));
        for (label, value) in &detail.fields {
            let _ = write!(
                context,
                "<tr><th>{}</th><td>{}</td></tr>",
                html_escape(label),
                html_cell(value, href)
            );
        }
        context.push_str("</table>");
        for action in &page.actions {
            if let Some(id) = action.command.strip_prefix("workspace ") {
                if !id.starts_with('<') {
                    let _ = write!(
                        context,
                        "<p>{}</p>",
                        html_link(&href(id, None, None), &action.label)
                    );
                }
            }
        }
    }
    for finding in &page.findings {
        if let Some(hint) = finding.hint() {
            let _ = write!(body, "<p class=\"muted\">{}</p>", html_escape(&hint));
            continue;
        }
        let _ = write!(
            body,
            "<p class=\"finding\">FINDING: {} ({})</p><ul>",
            html_escape(&finding.title),
            finding.items.len()
        );
        for item in &finding.items {
            let _ = write!(body, "<li>{}</li>", html_escape(item));
        }
        body.push_str("</ul>");
    }
    PageParts {
        head,
        figures,
        content: body,
        context,
    }
}

/// What the HTML view needs to let a browser do what the window does: follow the action
/// buttons of a page, run commands and fill in the same forms. Without it the pages are
/// shown read-only.
pub struct HtmlCommands<'a> {
    /// Where a command line is posted (fields `line` and `back`).
    pub run_url: String,
    /// Where a command that must be completed first is posted (fields `line` and `back`).
    pub prefill_url: String,
    /// The address of the page shown, to come back to.
    pub back: String,
    /// The address of a page and its selection.
    pub page_url: &'a dyn Fn(&str, Option<&str>) -> String,
    /// The page the address names and what is picked on it; `None` where no page is shown.
    pub shown: Option<(String, Option<String>)>,
    /// The address of the object workspace the page action "workspace" goes back to.
    pub workspace_url: String,
    /// The address of the form of an action button, by the verb of its command.
    pub form_url: &'a dyn Fn(&str) -> String,
    /// What can be created or changed here: (label, address of its form).
    pub forms: Vec<(String, String)>,
    /// What the last command said, and whether it worked.
    pub notice: Option<(String, bool)>,
    /// Where the container is taken out and brought in (the window's Container menu), when the
    /// renderer offers it.
    pub container: Option<ContainerLinks>,
    /// The window's "Past state" switch and slider.
    pub history: Option<HistoryLinks>,
    /// The window's "Find" over the list of a page.
    pub find: Option<FindBox>,
    /// The latest changes of everything, for the timeline of a page (oldest first).
    pub recent: Vec<TimelineEvent>,
}

/// Where the browser is in the history, and the addresses that move it.
#[derive(Clone, Debug, PartialEq)]
pub struct HistoryLinks {
    /// The history position shown, `None` for the current state.
    pub at: Option<u64>,
    pub last: u64,
    /// The same view in the past state (the latest position), and back to now.
    pub past_url: String,
    pub now_url: String,
    pub earlier_url: String,
    pub later_url: String,
    /// Where a position is posted (fields `position` and `view`).
    pub goto_url: String,
    pub view: String,
    /// The same view at a position: the address with `{at}` where the position goes.
    pub at_template: String,
}

/// The "Find" box of a list: only the rows that contain the text stay.
#[derive(Clone, Debug, PartialEq)]
pub struct FindBox {
    /// Where the text is posted (fields `text` and `view`).
    pub url: String,
    pub view: String,
    pub text: String,
}

fn html_history(links: &HistoryLinks) -> String {
    let button = |url: &str, label: &str| {
        format!("<a class=\"btn\" href=\"{}\">{label}</a>", html_escape(url))
    };
    match links.at {
        None if links.last == 0 => String::new(),
        None => format!("<p>{}</p>", button(&links.past_url, "Past state")),
        Some(at) => format!(
            "<form class=\"past\" method=\"post\" action=\"{}\">\
             <b>Past state: step {at} of {}.</b> Nothing can be changed here. {} {} \
             <input type=\"number\" name=\"position\" min=\"1\" max=\"{}\" value=\"{at}\" aria-label=\"History step\"> \
             <input type=\"hidden\" name=\"view\" value=\"{}\"><button>Go</button> {}</form>",
            html_escape(&links.goto_url),
            links.last,
            button(&links.earlier_url, "&#9664; Earlier"),
            button(&links.later_url, "Later &#9654;"),
            links.last,
            html_escape(&links.view),
            button(&links.now_url, "Now")
        ),
    }
}

/// The window's timeline strip: a dot for each recorded change of the centre and of what is
/// connected below it, the latest sixty, each a link to the state as it was then.
fn html_timeline(events: &[TimelineEvent], links: &HistoryLinks) -> String {
    const SHOWN: usize = 60;
    let skipped = events.len().saturating_sub(SHOWN);
    let shown = &events[skipped..];
    let (Some(first), Some(newest)) = (shown.first(), shown.last()) else {
        return String::new();
    };
    let mut output = format!(
        "<div class=\"timeline\"><span class=\"muted\">Timeline: {} changes, history positions {}-{} of {}</span><div>",
        shown.len(),
        first.position,
        newest.position,
        links.last
    );
    for event in shown {
        let colour = match event.layer.as_str() {
            "structure" => "#6e6e78",
            "characteristics" => "#2d5faf",
            "fmea" => "#d27814",
            "controls" => "#238c46",
            "quality" => "#be2d2d",
            "operations" => "#805aaf",
            _ => "#96969f",
        };
        let future = links.at.is_some_and(|at| event.position > at);
        let _ =
            write!(
            output,
            "<a class=\"dot{}\" style=\"background:{}\" href=\"{}\" title=\"{}: {} {}, {}\"></a>",
            if links.at == Some(event.position) { " now" } else { "" },
            if future { "#d7d7dc" } else { colour },
            html_escape(&links.at_template.replace("{at}", &event.position.to_string())),
            event.position,
            html_escape(&event.object_type),
            html_escape(&event.object_id),
            html_escape(&event.command)
        );
    }
    output.push_str(
        "</div><span class=\"muted\">grey: structure, blue: characteristics, orange: FMEA, \
         green: controls, red: quality, purple: operations</span></div>",
    );
    output
}

fn html_find(find: &FindBox) -> String {
    format!(
        "<form class=\"find-list\" method=\"post\" action=\"{}\">\
         <label class=\"inline\" for=\"find\">Find:</label> \
         <input id=\"find\" name=\"text\" value=\"{}\" placeholder=\"any word in a row\"> \
         <input type=\"hidden\" name=\"view\" value=\"{}\"><button>Find</button></form>",
        html_escape(&find.url),
        html_escape(&find.text),
        html_escape(&find.view)
    )
}

/// The easy view for a browser: the same worksheet the window draws, with a link for every
/// line and button.
pub struct EasyHtml<'a> {
    pub worksheet: &'a Worksheet,
    /// The area shown, an id of `EASY_AREAS`.
    pub area: &'a str,
    /// The news of the home area; empty elsewhere.
    pub news: &'a [String],
    /// The address of an area, of a line of this area, and of the form of a button.
    pub area_url: &'a dyn Fn(&str) -> String,
    pub row_url: &'a dyn Fn(&str) -> String,
    pub form_url: &'a dyn Fn(usize) -> String,
    pub find: FindBox,
    /// The address of the full view.
    pub full_url: String,
    pub notice: Option<(String, bool)>,
}

fn html_picture(name: Option<impl AsRef<str>>) -> String {
    name.and_then(|name| crate::pictures::data_uri(name.as_ref()))
        .map(|uri| format!("<img src=\"{uri}\" alt=\"\" width=\"22\" height=\"22\"> "))
        .unwrap_or_default()
}

/// The easy view as one HTML document (no scripts).
pub fn render_easy_html(easy: &EasyHtml, home: &str, href: HtmlHref) -> String {
    let sheet = easy.worksheet;
    let mut body = String::new();
    if let Some((text, ok)) = &easy.notice {
        let _ = write!(
            body,
            "<pre class=\"notice{}\">{}</pre>",
            if *ok { "" } else { " bad" },
            html_escape(text.trim_end())
        );
    }
    let _ = write!(
        body,
        "<p>{}</p><h1>What do you want to do?</h1><p class=\"areas\">",
        html_link(&easy.full_url, "Full view")
    );
    for (id, name) in EASY_AREAS {
        let _ = write!(
            body,
            "<a class=\"btn{}\" href=\"{}\">{}{}</a>",
            if id == easy.area { " on" } else { "" },
            html_escape(&(easy.area_url)(id)),
            html_picture(crate::pictures::easy_picture(id)),
            html_escape(name)
        );
    }
    let _ = write!(
        body,
        "</p><p class=\"muted\">{}</p>{}",
        html_escape(&sheet.hint),
        html_find(&easy.find)
    );

    let _ = write!(body, "<h2>{}</h2>", html_escape(&sheet.table.title));
    if sheet.table.rows.is_empty() {
        body.push_str("<p class=\"muted\">(none)</p>");
    } else {
        body.push_str("<table><tr>");
        for column in &sheet.table.columns {
            let _ = write!(body, "<th>{}</th>", html_escape(column));
        }
        body.push_str("</tr>");
        for row in &sheet.table.rows {
            let picked = sheet.selected.as_deref() == Some(row.id.as_str());
            body.push_str(if picked {
                "<tr class=\"picked\">"
            } else {
                "<tr>"
            });
            for (index, cell) in row.cells.iter().enumerate() {
                // The first cell picks the line, as a click on it does in the window.
                let text = if index == 0 {
                    let shown = cell.plain();
                    let shown = if shown.trim().is_empty() {
                        "(pick)"
                    } else {
                        &shown
                    };
                    html_link(&(easy.row_url)(&row.id), shown)
                } else {
                    html_cell(cell, href)
                };
                body.push_str(&html_td(cell, &text));
            }
            body.push_str("</tr>");
        }
        body.push_str("</table>");
    }
    for chart in &sheet.charts {
        body.push_str(&html_chart(chart));
    }

    body.push_str("<p class=\"tasks\">");
    for (index, offered) in sheet.buttons.iter().enumerate() {
        let picture = html_picture(crate::pictures::task_picture(offered.label));
        let _ = match &offered.form {
            Some(_) => write!(
                body,
                "<a class=\"btn{}\" href=\"{}\">{picture}{}</a>",
                if offered.suggested { " on" } else { "" },
                html_escape(&(easy.form_url)(index)),
                html_escape(offered.label)
            ),
            None => write!(
                body,
                "<span class=\"btn off\">{picture}{}</span>",
                html_escape(offered.label)
            ),
        };
    }
    body.push_str("</p>");

    if !easy.news.is_empty() {
        body.push_str("<h2>Buzz news</h2><ul>");
        for line in easy.news {
            let _ = write!(body, "<li>{}</li>", html_escape(line));
        }
        body.push_str("</ul>");
    }
    if let Some(detail) = &sheet.detail {
        body.push_str("<h2>Selected line</h2><table>");
        for (name, value) in &detail.fields {
            let _ = write!(
                body,
                "<tr><th>{}</th><td>{}</td></tr>",
                html_escape(name),
                html_cell(value, href)
            );
        }
        body.push_str("</table>");
    }
    html_shell("Open-EQMS", home, &body, false)
}

/// The files the window and the browser can bring in: the word of the command
/// (`import-<kind>`) and what the button says.
pub const IMPORTS: [(&str, &str); 10] = [
    ("container", "Import shared container (JSON)"),
    ("fmea", "Import Open FMEA container"),
    ("ppap", "Import Open PPAP backup"),
    ("aqdef", "Import measurements (Q-DAS .dfq file)"),
    ("customers", "Import customers (CSV: name and code)"),
    ("meetings", "Import the daily meeting log (CSV)"),
    ("events", "Import the weekly quality events (CSV)"),
    ("tolerances", "Import a tolerance table (CSV)"),
    ("emails", "Import e-mail (.eml, .msg or .mbox file)"),
    ("documents", "Import a document (Office, LibreOffice, PDF)"),
];

/// What the browser's settings page shows: the window's Settings dialog, its "AI leads" box
/// and the owner's tools of its menu.
pub struct SettingsHtml<'a> {
    /// Every level of friendliness: number, name, what it means.
    pub levels: &'a [(u8, &'a str, &'a str)],
    pub level: u8,
    pub cartoons: bool,
    pub ai_lead: bool,
    /// What to tell an AI, while it is allowed to lead.
    pub ai_prompt: Option<String>,
    pub tools: &'a [&'a str],
    /// Where the settings (fields `level`, `cartoons`), the AI switch (`on`) and a tool
    /// (`tool`) are posted.
    pub settings_url: String,
    pub ai_url: String,
    pub tool_url: String,
    pub notice: Option<(String, bool)>,
    /// The file the records are kept in.
    pub records: String,
}

/// The settings page as one HTML document (no scripts).
pub fn render_settings_html(settings: &SettingsHtml, home: &str) -> String {
    let mut body = String::new();
    if let Some((text, ok)) = &settings.notice {
        let _ = write!(
            body,
            "<pre class=\"notice{}\">{}</pre>",
            if *ok { "" } else { " bad" },
            html_escape(text.trim_end())
        );
    }
    let _ = write!(
        body,
        "<h1>Settings</h1><h2>How friendly should it be?</h2><form method=\"post\" action=\"{}\">",
        html_escape(&settings.settings_url)
    );
    for (level, name, meaning) in settings.levels {
        let _ = write!(
            body,
            "<label class=\"level\"><input type=\"radio\" name=\"level\" value=\"{level}\"{}> <b>{}</b> \
             <span class=\"muted\">{}</span></label>",
            if *level == settings.level {
                " checked"
            } else {
                ""
            },
            html_escape(name),
            html_escape(meaning)
        );
    }
    let _ = write!(
        body,
        "<label class=\"level\"><input type=\"checkbox\" name=\"cartoons\" value=\"on\"{}> \
         Show the cartoon panel at the bottom</label><p><button>Save</button></p></form>",
        if settings.cartoons { " checked" } else { "" }
    );
    let (on, button, says) = if settings.ai_lead {
        ("0", "Stop the AI", "An AI is allowed to lead this project.")
    } else {
        (
            "1",
            "Let an AI lead",
            "An AI is not allowed to lead this project.",
        )
    };
    let _ = write!(
        body,
        "<h2>AI leads</h2><form method=\"post\" action=\"{}\"><p>{says}</p>\
         <input type=\"hidden\" name=\"on\" value=\"{on}\"><button>{button}</button></form>",
        html_escape(&settings.ai_url)
    );
    if let Some(prompt) = &settings.ai_prompt {
        let _ = write!(
            body,
            "<p class=\"muted\">What to tell the AI:</p><pre class=\"notice\">{}</pre>",
            html_escape(prompt)
        );
    }
    body.push_str(
        "<h2>Tools</h2><p class=\"muted\">The HTML files of this computer, opened by the \
         application in the default browser.</p>",
    );
    for (index, name) in settings.tools.iter().enumerate() {
        let _ = write!(
            body,
            "<form class=\"inline\" method=\"post\" action=\"{}\">\
             <input type=\"hidden\" name=\"tool\" value=\"{index}\"><button>{}</button></form>",
            html_escape(&settings.tool_url),
            html_escape(name)
        );
    }
    let _ = write!(
        body,
        "<h2>Your records</h2><p>They are kept in <code>{}</code>. Copy that file to take them \
         along.</p>",
        html_escape(&settings.records)
    );
    html_document("Settings", home, &body)
}

/// What the Connections page shows. A password is never given back to it.
pub struct ConnectionsHtml {
    /// Where the form is posted; the button pressed is the field `action`.
    pub url: String,
    pub entered: crate::connections::Entered,
    pub has_password: bool,
    pub signed_in: bool,
    pub notice: Option<(String, bool)>,
}

/// The Connections page as one HTML document (no scripts).
pub fn render_connections_html(shown: &ConnectionsHtml, home: &str) -> String {
    let mut body = String::new();
    if let Some((text, ok)) = &shown.notice {
        let _ = write!(
            body,
            "<pre class=\"notice{}\">{}</pre>",
            if *ok { "" } else { " bad" },
            html_escape(text.trim_end())
        );
    }
    let entered = &shown.entered;
    let field = |body: &mut String, label: &str, name: &str, value: &str, hint: &str| {
        let _ = write!(
            body,
            "<p><label>{}<br><input type=\"text\" name=\"{name}\" value=\"{}\" size=\"60\" \
             placeholder=\"{}\"></label></p>",
            html_escape(label),
            html_escape(value),
            html_escape(hint)
        );
    };
    let checked = |on: bool| if on { " checked" } else { "" };
    let _ = write!(
        body,
        "<h1>Connections</h1><p class=\"muted\">What is entered here brings new content in by \
         itself. Passwords are kept on this computer only, protected by your Windows account; \
         they are never written into the container.</p>\
         <form method=\"post\" action=\"{}\" autocomplete=\"off\"><h2>Mailbox (IMAP)</h2>",
        html_escape(&shown.url)
    );
    field(
        &mut body,
        "Server",
        "server",
        &entered.server,
        "imap.example.com",
    );
    field(&mut body, "User name", "user", &entered.user, "");
    let _ = write!(
        body,
        "<p><label>Password or app password<br><input type=\"password\" name=\"password\" \
         size=\"60\" autocomplete=\"new-password\" placeholder=\"{}\"></label></p>",
        if shown.has_password {
            "a password is kept; leave empty to keep it"
        } else {
            ""
        }
    );
    field(&mut body, "Mail folder", "folder", &entered.folder, "INBOX");
    let _ = write!(
        body,
        "<p><label><input type=\"checkbox\" name=\"sent\" value=\"on\"{}> Also read the mail I sent</label></p>",
        checked(entered.sent)
    );
    field(
        &mut body,
        "First look goes back (days)",
        "days",
        &entered.days,
        "30",
    );
    body.push_str(
        "<h2>Microsoft 365 and SharePoint</h2><p class=\"muted\">Needs an application \
         registered for your organisation. Your password is typed on Microsoft's page only.</p>",
    );
    field(
        &mut body,
        "Directory (tenant)",
        "tenant",
        &entered.tenant,
        "",
    );
    field(
        &mut body,
        "Application (client) ID",
        "client",
        &entered.client,
        "",
    );
    field(
        &mut body,
        "SharePoint site",
        "site",
        &entered.site,
        "https://organisation.sharepoint.com/sites/name",
    );
    let _ = write!(
        body,
        "<p><label><input type=\"checkbox\" name=\"mail\" value=\"on\"{}> Read my mail</label></p>\
         <p><button name=\"action\" value=\"signin\">Sign in...</button> \
         <button name=\"action\" value=\"finish\">I have signed in</button> \
         <span class=\"muted\">{}</span></p>\
         <h2>Shared folder (SharePoint or OneDrive on this disk, a network folder)</h2>",
        checked(entered.mail),
        if shown.signed_in {
            "signed in"
        } else {
            "not signed in"
        }
    );
    field(
        &mut body,
        "Folder",
        "watched",
        &entered.watched,
        "the whole path",
    );
    let _ = write!(
        body,
        "<p><label><input type=\"checkbox\" name=\"watched_mail\" value=\"on\"{}> \
         The folder holds e-mail (.eml or .msg files)</label></p><h2>Automation</h2>",
        checked(entered.watched_mail)
    );
    field(
        &mut body,
        "Fetch every (minutes); 0 means only when asked",
        "every",
        &entered.every,
        "0",
    );
    body.push_str(
        "<p><button name=\"action\" value=\"fetch\">Fetch now</button> \
         <button name=\"action\" value=\"save\">Save</button> \
         <button name=\"action\" value=\"forget\">Forget passwords</button></p></form>",
    );
    html_document("Connections", home, &body)
}

/// The page where the sections of a report are chosen, as one HTML document.
pub fn render_report_choice_html(url: &str, sections: &[(&str, &str)], home: &str) -> String {
    let mut body = format!(
        "<h1>Report: choose the sections</h1><form method=\"post\" action=\"{}\">",
        html_escape(url)
    );
    for (name, id) in sections {
        let _ = write!(
            body,
            "<p><label><input type=\"checkbox\" name=\"section\" value=\"{}\" checked> {}</label></p>",
            html_escape(id),
            html_escape(name)
        );
    }
    body.push_str("<p><label>Who it is for <select name=\"for\">");
    for name in open_eqms_security::Clearance::NAMES {
        let _ = write!(body, "<option value=\"{name}\">{name}</option>");
    }
    body.push_str(
        "</select></label></p><p><button name=\"kind\" value=\"management\">Report (PDF)</button> \
         <button name=\"kind\" value=\"slides\">Slides (PDF)</button></p></form>",
    );
    html_document("Report", home, &body)
}

/// The page that asks who something is for before it is made: one link for each recipient.
pub fn render_recipient_html(links: &[(String, String)], home: &str) -> String {
    let mut body = "<h1>Who is it for?</h1><p>What the recipient may not be sent is left out. A record that is not classified counts as internal.</p>".to_owned();
    for (said, url) in links {
        let _ = write!(
            body,
            "<p><a class=\"btn\" href=\"{}\">{}</a></p>",
            html_escape(url),
            html_escape(said)
        );
    }
    html_document("Who is it for?", home, &body)
}

/// The addresses of the container's menu in a browser: downloads and file uploads.
#[derive(Clone, Debug, PartialEq)]
pub struct ContainerLinks {
    /// The shared container as JSON, as a download.
    pub export_url: String,
    /// The container itself (the journal of commands), as a download.
    pub journal_url: String,
    /// The address the uploads go to: `<this>/container`, `<this>/fmea`, `<this>/ppap`.
    pub import_url: String,
    /// Every page and the container as one HTML file, as a download.
    pub html_url: String,
    /// The page where the connections are set up.
    pub connections_url: String,
    /// The reports as PDF files, each a name and its address.
    pub reports: Vec<(String, String)>,
}

/// The Container menu of the window, as links and file forms (no script is needed).
fn html_container_box(links: &ContainerLinks) -> String {
    let mut body = format!(
        "<h2>Container</h2><p><a class=\"btn\" href=\"{}\">Export shared container (JSON)</a> \
         <a class=\"btn\" href=\"{}\">Save container (journal)</a>          <a class=\"btn\" href=\"{}\">Everything as one HTML file</a></p>",
        html_escape(&links.export_url),
        html_escape(&links.journal_url),
        html_escape(&links.html_url)
    );
    let _ = write!(
        body,
        "<p><a class=\"btn\" href=\"{}\">Connections (mail, SharePoint, folders)</a></p>",
        html_escape(&links.connections_url)
    );
    if !links.reports.is_empty() {
        body.push_str("<h2>Reports</h2><p>");
        for (label, url) in &links.reports {
            let _ = write!(
                body,
                "<a class=\"btn\" href=\"{}\">{}</a> ",
                html_escape(url),
                html_escape(label)
            );
        }
        body.push_str("</p>");
    }
    for (kind, label) in IMPORTS {
        let accept = match kind {
            "emails" => ".eml,.msg,.mbox,message/rfc822,application/mbox",
            "documents" => ".docx,.docm,.doc,.xlsx,.xlsm,.xls,.pptx,.pptm,.ppt,.pps,.odt,.ods,.odp,.pdf,.txt,.md,.csv,.html",
            "customers" | "meetings" | "events" | "tolerances" => {
                ".csv,.xlsx,.xlsm,.xls,.ods,.docx,.doc,.odt"
            }
            _ => ".json,.container,.csv,application/json,text/csv",
        };
        // Messages and documents come many at a time: Ctrl+A in a folder takes it whole.
        let many = if matches!(kind, "emails" | "documents") {
            " multiple"
        } else {
            ""
        };
        let _ = write!(
            body,
            "<form class=\"cmd\" method=\"post\" action=\"{}/{kind}\" enctype=\"multipart/form-data\">\
             <label for=\"file-{kind}\">{label}</label> \
             <input type=\"file\" id=\"file-{kind}\" name=\"file\" accept=\"{accept}\"{many} required> \
             <button>Import</button></form>",
            html_escape(&links.import_url)
        );
    }
    body
}

fn html_post_button(url: &str, line: &str, back: &str, label: &str) -> String {
    format!(
        "<form method=\"post\" action=\"{}\" class=\"inline\"><input type=\"hidden\" name=\"line\" value=\"{}\">\
         <input type=\"hidden\" name=\"back\" value=\"{}\"><button>{}</button></form>",
        html_escape(url),
        html_escape(line),
        html_escape(back),
        html_escape(label)
    )
}

fn html_notice(commands: &HtmlCommands) -> String {
    match &commands.notice {
        Some((text, ok)) => format!(
            "<pre class=\"notice{}\">{}</pre>",
            if *ok { "" } else { " bad" },
            html_escape(text.trim_end())
        ),
        None => String::new(),
    }
}

/// The action buttons of a page: each does what the same button does in the window.
fn html_actions(page: &Page, commands: &HtmlCommands) -> String {
    let mut body = String::new();
    for action in &page.actions {
        let label = &action.label;
        match crate::actions::action_click(&action.command) {
            crate::actions::ActionClick::Page(id, select) => {
                let url = (commands.page_url)(&id, select.as_deref());
                let _ = write!(
                    body,
                    "<a class=\"btn\" href=\"{}\">{}</a>",
                    html_escape(&url),
                    html_escape(label)
                );
            }
            crate::actions::ActionClick::Workspace => {
                let _ = write!(
                    body,
                    "<a class=\"btn\" href=\"{}\">{}</a>",
                    html_escape(&commands.workspace_url),
                    html_escape(label)
                );
            }
            crate::actions::ActionClick::Run(line) => {
                body.push_str(&html_post_button(
                    &commands.run_url,
                    &line,
                    &commands.back,
                    label,
                ));
            }
            crate::actions::ActionClick::Prefill(line) => {
                body.push_str(&html_post_button(
                    &commands.prefill_url,
                    &line,
                    &commands.back,
                    label,
                ));
            }
            crate::actions::ActionClick::Form(_) => {
                let _ = write!(
                    body,
                    "<a class=\"btn\" href=\"{}\">{}</a>",
                    html_escape(&(commands.form_url)(&crate::actions::form_key(
                        &action.command
                    ))),
                    html_escape(label)
                );
            }
        }
    }
    if body.is_empty() {
        body
    } else {
        format!("<p>{body}</p>")
    }
}

/// The forms of what can be created or changed here, as buttons.
fn html_forms(commands: &HtmlCommands) -> String {
    if commands.forms.is_empty() {
        return String::new();
    }
    let mut body = String::from("<p class=\"muted\">Create or change:</p><p>");
    for (label, url) in &commands.forms {
        let _ = write!(
            body,
            "<a class=\"btn\" href=\"{}\">{}</a>",
            html_escape(url),
            html_escape(label)
        );
    }
    body.push_str("</p>");
    body
}

/// The command box: the window's command bar, as a form.
fn html_command_box(commands: &HtmlCommands) -> String {
    let container = commands
        .container
        .as_ref()
        .map(html_container_box)
        .unwrap_or_default();
    let command = format!(
        "<div class=\"term\"><b>Command</b><form class=\"cmd\" method=\"post\" action=\"{}\">\
         <input type=\"hidden\" name=\"back\" value=\"{}\">\
         <input type=\"text\" name=\"line\" placeholder=\"a command, as in the shell\" autocomplete=\"off\"> \
         <button>Run</button></form></div>",
        html_escape(&commands.run_url),
        html_escape(&commands.back)
    );
    command + &container
}

/// A form of the window as an HTML form: the same fields, the same command line when it is
/// sent. `values` are what was typed before (one per field), `error` why it was refused.
/// The measuring sheet as a page: the gauge, the day and one large field the cursor is in,
/// so that a gauge that types (or a person) records a value with each Enter. The fields are
/// `f0` (the reading), `f1` (the gauge) and `f2` (the day). `notice` says what became of the
/// last reading, and whether it was taken.
pub fn render_measure_html(
    sheet: &MeasureSheet,
    post_url: &str,
    day: &str,
    sample: &str,
    notice: Option<(&str, bool)>,
    home: &str,
    done: &str,
) -> String {
    let title = format!("Measure: {}", sheet.title);
    let mut body = format!("<h1>{}</h1>", html_escape(&title));
    if !sheet.requirement.is_empty() {
        let _ = write!(
            body,
            "<p>Requirement: <b>{}</b></p>",
            html_escape(&sheet.required())
        );
    }
    if let Some((text, ok)) = notice {
        let _ = write!(
            body,
            "<pre class=\"notice{}\">{}</pre>",
            if ok { "" } else { " bad" },
            html_escape(text)
        );
    }
    if sheet.gauges.is_empty() {
        body.push_str(
            "<p>No measuring equipment is registered yet: register it with <b>New gauge</b> \
             (on the SPC or the MSA page), then measure.</p>",
        );
    } else {
        let _ = write!(
            body,
            "<form method=\"post\" action=\"{}\"><label for=\"f1\">Gauge</label>\
             <select id=\"f1\" name=\"f1\" required>",
            html_escape(post_url)
        );
        if sheet.gauge.is_none() {
            body.push_str("<option value=\"\">(choose)</option>");
        }
        for (id, label) in &sheet.gauges {
            let _ = write!(
                body,
                "<option value=\"{}\"{}>{} {}</option>",
                html_escape(id),
                if sheet.gauge.as_ref() == Some(id) {
                    " selected"
                } else {
                    ""
                },
                html_escape(id),
                html_escape(label)
            );
        }
        let _ = write!(
            body,
            "</select><label for=\"f2\">Day</label>\
             <input type=\"date\" id=\"f2\" name=\"f2\" value=\"{}\" required>\
             <label for=\"f3\">Part / batch (optional; stays until changed)</label>\
             <input type=\"text\" id=\"f3\" name=\"f3\" value=\"{}\" maxlength=\"80\" \
             autocomplete=\"off\">\
             <label for=\"f0\">Reading (then Enter)</label>\
             <input type=\"text\" id=\"f0\" name=\"f0\" autocomplete=\"off\" autofocus required \
             style=\"font-size:28px;width:10em;min-width:0\">\
             <p><button>Record</button> <a href=\"{}\">Done</a></p></form>",
            html_escape(day),
            html_escape(sample),
            html_escape(done)
        );
    }
    if !sheet.lines.is_empty() {
        body.push_str(
            "<h2>Latest values</h2><table><tr><th>No.</th><th>Value</th><th>Meets it</th>\
             <th>Gauge</th><th>Day</th><th>Part / batch</th></tr>",
        );
        for line in &sheet.lines {
            let (verdict, colour) = line.verdict();
            let _ = write!(
                body,
                "<tr><td>{}</td><td class=\"nw\">{}</td><td style=\"color:{colour}\">{}</td>\
                 <td>{}</td><td class=\"nw\">{}</td><td>{}</td></tr>",
                line.number,
                html_escape(&line.value),
                html_escape(&verdict),
                html_escape(&line.gauge),
                html_escape(&line.date),
                html_escape(&line.sample)
            );
        }
        body.push_str("</table>");
    }
    html_shell(&title, home, &body, true)
}

/// A measured gage study as a page: whose turn it is, one field for the reading (Enter
/// records it) and, when every reading is in, the button that records the study. The buttons
/// send `do` = enter, back, save or discard; the reading is `reading`.
pub fn render_study_html(
    session: &GageSession,
    post_url: &str,
    notice: Option<(&str, bool)>,
    home: &str,
) -> String {
    let title = format!("Study: {}", session.title);
    let mut body = format!("<h1>{}</h1><p>", html_escape(&title));
    if !session.gauge.is_empty() {
        let _ = write!(
            body,
            "Gauge {} {}",
            html_escape(&session.gauge),
            html_escape(&session.gauge_label)
        );
    }
    if let Some(reference) = &session.reference {
        let _ = write!(
            body,
            " | Reference {} {}",
            html_escape(reference),
            html_escape(&session.unit)
        );
    }
    if let Some(tolerance) = &session.tolerance {
        let _ = write!(
            body,
            " | Tolerance {} {}",
            html_escape(tolerance),
            html_escape(&session.unit)
        );
    }
    body.push_str("</p>");
    if let Some((text, ok)) = notice {
        let _ = write!(
            body,
            "<pre class=\"notice{}\">{}</pre>",
            if ok { "" } else { " bad" },
            html_escape(text)
        );
    }
    let post = html_escape(post_url);
    let button = |what: &str, text: &str| {
        format!(
            "<form class=\"inline\" method=\"post\" action=\"{post}\">\
             <input type=\"hidden\" name=\"do\" value=\"{what}\"><button>{text}</button></form> "
        )
    };
    match session.next() {
        // Judged: two large buttons, and no field to type in.
        Some(turn) if session.judged => {
            let _ = write!(
                body,
                "<h2 style=\"font-size:22px\">{}</h2>",
                html_escape(&turn.text())
            );
            for (value, text) in [("1", "OK"), ("0", "Not OK")] {
                let _ = write!(
                    body,
                    "<form class=\"inline\" method=\"post\" action=\"{post}\">\
                     <input type=\"hidden\" name=\"do\" value=\"enter\">\
                     <input type=\"hidden\" name=\"reading\" value=\"{value}\">\
                     <button style=\"font-size:28px;padding:14px 36px;margin-right:16px\">{text}\
                     </button></form>"
                );
            }
        }
        Some(turn) => {
            let _ = write!(
                body,
                "<h2 style=\"font-size:22px\">{}</h2>\
                 <form method=\"post\" action=\"{post}\">\
                 <input type=\"hidden\" name=\"do\" value=\"enter\">\
                 <label for=\"reading\">Reading (then Enter)</label>\
                 <input type=\"text\" id=\"reading\" name=\"reading\" autocomplete=\"off\" autofocus \
                 required style=\"font-size:28px;width:10em;min-width:0\">\
                 <p><button>Record</button></p></form>",
                html_escape(&turn.text())
            );
        }
        None => {
            let _ = write!(
                body,
                "<h2 style=\"font-size:22px\">Every {} is in: save the study</h2>",
                session.noun()
            );
            body.push_str(&button("save", "Save study"));
        }
    }
    let _ = write!(
        body,
        "<p>{} of {} {}s. Nothing is recorded before <b>Save study</b>.</p>",
        session.done(),
        session.total(),
        session.noun()
    );
    if session.done() > 0 {
        body.push_str(&button("back", "Take back the last"));
    }
    body.push_str(&button("discard", "Throw the study away"));
    if session.done() > 0 {
        let alone = session.reference.is_some();
        let listed = session.listed(30);
        let _ = write!(body, "<h2>Latest {}s</h2><table><tr>", session.noun());
        body.push_str(if alone {
            "<th>No.</th>"
        } else {
            "<th>Appraiser</th><th>Part</th><th>Trial</th>"
        });
        body.push_str("<th>Reading</th></tr>");
        for (turn, reading) in session.latest().take(listed) {
            body.push_str("<tr>");
            if !alone {
                let _ = write!(body, "<td>{}</td><td>{}</td>", turn.appraiser, turn.part);
            }
            let _ = write!(
                body,
                "<td>{}</td><td class=\"nw\">{}</td></tr>",
                turn.trial,
                html_escape(&session.shown(reading))
            );
        }
        body.push_str("</table>");
    }
    html_shell(&title, home, &body, true)
}

pub fn render_form_html(
    form: &ActionForm,
    post_url: &str,
    values: &[String],
    error: Option<&str>,
    home: &str,
) -> String {
    render_form_html_in(form, post_url, values, error, home, true, None)
}

/// The same form, laid out for the full view (`side`, with the menu) or the easy view.
/// `cancel` is where the form was opened from: leaving it there writes nothing.
pub fn render_form_html_in(
    form: &ActionForm,
    post_url: &str,
    values: &[String],
    error: Option<&str>,
    home: &str,
    side: bool,
    cancel: Option<&str>,
) -> String {
    let mut body = format!("<h1>{}</h1>", html_escape(&form.label));
    if let Some(error) = error {
        let _ = write!(
            body,
            "<pre class=\"notice bad\">{}</pre>",
            html_escape(error)
        );
    }
    let _ = write!(
        body,
        "<form method=\"post\" action=\"{}\">",
        html_escape(post_url)
    );
    for (index, field) in form.fields().into_iter().enumerate() {
        let value = values
            .get(index)
            .map_or(field.default.as_str(), String::as_str);
        let name = format!("f{index}");
        let required = if field.required { " required" } else { "" };
        let _ = write!(
            body,
            "<label for=\"{name}\">{}{}</label>",
            html_escape(&field.label),
            if field.required { " *" } else { "" }
        );
        match &field.kind {
            FieldKind::Text => {
                // A date is picked from the browser's own calendar; a value that is not a
                // date stays in a text box, so that nothing typed is lost.
                let kind = if field.is_date()
                    && (value.is_empty() || crate::calendar::parts(value).is_some())
                {
                    "date"
                } else {
                    "text"
                };
                let _ = write!(
                    body,
                    "<input type=\"{kind}\" id=\"{name}\" name=\"{name}\" value=\"{}\"{required}>",
                    html_escape(value)
                );
            }
            FieldKind::Choice(choices) => {
                let _ = write!(body, "<select id=\"{name}\" name=\"{name}\"{required}>");
                if !field.required {
                    body.push_str("<option value=\"\"></option>");
                } else if !choices.iter().any(|(choice, _)| choice == value) {
                    // Nothing is taken because nobody touched the list.
                    body.push_str("<option value=\"\">(choose)</option>");
                }
                for (choice, label) in choices {
                    let _ = write!(
                        body,
                        "<option value=\"{}\"{}>{}</option>",
                        html_escape(choice),
                        if choice == value { " selected" } else { "" },
                        html_escape(label)
                    );
                }
                body.push_str("</select>");
            }
            FieldKind::Pick { options, free } => {
                if *free {
                    let _ = write!(
                        body,
                        "<input type=\"text\" id=\"{name}\" name=\"{name}\" list=\"{name}-list\" value=\"{}\"{required}>\
                         <datalist id=\"{name}-list\">",
                        html_escape(value)
                    );
                    for option in options {
                        let _ = write!(
                            body,
                            "<option value=\"{}\">{}</option>",
                            html_escape(option.value),
                            html_escape(option.label)
                        );
                    }
                    body.push_str("</datalist>");
                } else {
                    let _ = write!(body, "<select id=\"{name}\" name=\"{name}\"{required}>");
                    if !field.required {
                        body.push_str("<option value=\"\"></option>");
                    }
                    for option in options {
                        let _ = write!(
                            body,
                            "<option value=\"{}\"{}>{}</option>",
                            html_escape(option.value),
                            if option.value == value {
                                " selected"
                            } else {
                                ""
                            },
                            html_escape(option.label)
                        );
                    }
                    body.push_str("</select>");
                }
            }
        }
    }
    let _ = write!(body, "<p><button>{}</button>", form.confirm_label());
    if let Some(cancel) = cancel {
        let _ = write!(body, " <a href=\"{}\">Cancel</a>", html_escape(cancel));
    }
    body.push_str("</p></form>");
    html_shell(&form.label, home, &body, side)
}

/// The command box alone, with a command to complete in it.
pub fn render_command_html(
    line: &str,
    error: Option<&str>,
    run_url: &str,
    back: &str,
    home: &str,
) -> String {
    let mut body = String::from("<h1>Complete the command</h1>");
    if let Some(error) = error {
        let _ = write!(
            body,
            "<pre class=\"notice bad\">{}</pre>",
            html_escape(error)
        );
    }
    let _ = write!(
        body,
        "<form class=\"cmd\" method=\"post\" action=\"{}\">\
         <input type=\"hidden\" name=\"back\" value=\"{}\">\
         <input type=\"text\" name=\"line\" value=\"{}\" autocomplete=\"off\"> \
         <button>Run</button></form>",
        html_escape(run_url),
        html_escape(back),
        html_escape(line)
    );
    html_document("Open-EQMS", home, &body)
}

/// The workspace start page as one HTML document (no scripts).
pub fn render_start_html(
    page: &Page,
    home: &str,
    href: HtmlHref,
    commands: Option<&HtmlCommands>,
) -> String {
    // A row does in the browser what it does in the window: it opens the page its line names,
    // or the page of its menu area; otherwise it is picked on the page shown, and what is
    // picked leads to its card.
    let shown = commands.and_then(|commands| Some((commands, commands.shown.as_ref()?)));
    let named = page
        .tables
        .iter()
        .flat_map(|table| &table.rows)
        .filter_map(|row| {
            let link = row
                .cells
                .iter()
                .find_map(|cell| crate::actions::page_link(&cell.plain()))?;
            Some((row.id.as_str(), link))
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    let picked = page
        .charts
        .iter()
        .find_map(|chart| chart.graph.as_ref()?.nodes.first())
        .map(|node| node.id.as_str())
        .or_else(|| shown.and_then(|(_, (_, select))| select.as_deref()));
    let row_href = |id: &str| match shown {
        Some((commands, (route, _))) if picked != Some(id) => match named.get(id) {
            Some((page, select)) => (commands.page_url)(page, select.as_deref()),
            None => match area_page(id) {
                Some(page) => (commands.page_url)(&page, None),
                None => (commands.page_url)(route, Some(id)),
            },
        },
        _ => href(id, None, None),
    };
    let parts = html_page_parts(page, href, &row_href);
    // The window shows the picked record beside the page; here a link leads to it.
    let card = shown
        .and(picked)
        .filter(|id| id.starts_with("q-") || id.starts_with("asset-"));
    let mut body = parts.head;
    if let Some(id) = card {
        let link = html_link(&href(id, None, None), &format!("Open the card of {id}"));
        let _ = write!(body, "<p>Picked: {link}</p>");
    }
    let mut tools = String::new();
    if let Some(commands) = commands {
        body.push_str(&html_notice(commands));
        // The guidelines of the page shown, as the window's Guide button does.
        let guide = match &commands.shown {
            Some((shown, _)) if shown != "guidelines" => format!(
                "<p>{}</p>",
                html_link(
                    &(commands.page_url)("guidelines", Some(shown)),
                    "Guide: how to work on this page"
                )
            ),
            _ => String::new(),
        };
        tools = format!(
            "<div class=\"bar\">{guide}{}{}{}{}</div>",
            commands
                .history
                .as_ref()
                .map(html_history)
                .unwrap_or_default(),
            html_actions(page, commands),
            html_forms(commands),
            commands.find.as_ref().map(html_find).unwrap_or_default()
        );
    }
    body.push_str(&parts.figures);
    body.push_str(&tools);
    let context = if parts.context.is_empty() {
        "<p><b>Nothing selected</b></p><p class=\"muted\">Click an identity or the first words of a row to see the record.</p>".to_owned()
    } else {
        parts.context
    };
    let _ = write!(
        body,
        "<div class=\"work\"><div class=\"content\">{}</div><aside class=\"context\"><h3>Context</h3>{context}</aside></div>",
        parts.content
    );
    if let Some(commands) = commands {
        if let Some(links) = &commands.history {
            body.push_str(&html_timeline(&commands.recent, links));
        }
        body.push_str(&html_command_box(commands));
    }
    let document = html_document("Open-EQMS", home, &body);
    match shown {
        Some((_, (route, _))) => mark_current(document, home, route),
        None => document,
    }
}

/// Marks the entry of the page shown in the menu at the side, and opens the area it is in.
fn mark_current(mut document: String, home: &str, page: &str) -> String {
    let tab = format!("<a href=\"{}\">", html_escape(&format!("{home}p/{page}/-")));
    if let Some(row) = document.find("<nav class=\"screens\"") {
        let end = document[row..]
            .find("</nav>")
            .map_or(row, |found| row + found);
        if let Some(at) = document[row..end].find(&tab) {
            document.insert_str(row + at + 2, " class=\"on\"");
        }
    }
    let Some(menu) = document.find("<nav class=\"side\"") else {
        return document;
    };
    let entry = format!("<a href=\"{}\">", html_escape(&format!("{home}p/{page}/-")));
    let Some(at) = document[menu..].find(&entry).map(|found| menu + found) else {
        return document;
    };
    document.insert_str(at + 2, " class=\"on\"");
    if let Some(folded) = document[menu..at]
        .rfind("<details>")
        .map(|found| menu + found)
    {
        if !document[folded..at].contains("</details>") {
            document.insert_str(folded + "<details".len(), " open");
        }
    }
    document
}

/// An object workspace as one HTML document: the same View Model the native window draws,
/// with links instead of clicks and no scripts.
pub fn render_workspace_html(
    workspace: &ObjectWorkspace,
    home: &str,
    href: HtmlHref,
    commands: Option<&HtmlCommands>,
) -> String {
    let centre = workspace.object_id.as_str();
    let mut body = commands.map(html_notice).unwrap_or_default();
    if let Some(history) = commands.and_then(|commands| commands.history.as_ref()) {
        body.push_str(&html_history(history));
    }
    let _ = write!(
        body,
        "<h1>{} <span class=\"muted\">{} {}</span></h1>",
        html_escape(&workspace.title),
        html_escape(&workspace.object_type),
        html_escape(centre)
    );
    if let Some(at) = &workspace.as_of {
        let _ = write!(
            body,
            "<p style=\"color:#d27814\">Past state: as of history position {}</p>",
            html_escape(at)
        );
    }
    body.push_str("<p class=\"thread\"><span class=\"muted\">Thread:</span> ");
    let steps = workspace
        .thread
        .iter()
        .map(|step| {
            if step.id == centre {
                format!("<b>{}</b>", html_escape(&step.title))
            } else {
                html_link(&href(&step.id, None, None), &step.title)
            }
        })
        .collect::<Vec<_>>();
    body.push_str(&steps.join(" &gt; "));
    body.push_str("</p><p class=\"tabs\">");
    for tab in &workspace.layers {
        let text = format!("{} ({})", tab.title, tab.count);
        if !tab.available {
            let _ = write!(
                body,
                "<span class=\"off\" title=\"No content in the demo yet\">{}</span>",
                html_escape(&text)
            );
        } else if tab.id == workspace.active_layer {
            let _ = write!(body, "<span class=\"on\">{}</span>", html_escape(&text));
        } else {
            body.push_str(&html_link(&href(centre, Some(tab.id), None), &text));
        }
    }
    body.push_str("</p>");
    // The actions stand under the Context, on the right, as in the window.
    let mut actions = String::new();
    if let Some(commands) = commands {
        actions.push_str(&html_forms(commands));
    } else if !workspace.actions.is_empty() {
        actions.push_str("<p class=\"muted\">Can do here (run in the window's command bar or the shell):</p><ul>");
        for action in &workspace.actions {
            let _ = write!(
                actions,
                "<li>{}: <code>{}</code></li>",
                html_escape(&action.label),
                html_escape(&action.template())
            );
        }
        actions.push_str("</ul>");
    }
    body.push_str("<div class=\"cols ws\"><div>");
    body.push_str(&html_table(&workspace.context, href, &|id| {
        href(id, None, None)
    }));
    body.push_str(&actions);
    body.push_str("</div><div>");
    let layer = workspace.active_layer;
    let history = layer == "history";
    let row_href = |id: &str| {
        if history {
            href(id, None, None)
        } else {
            href(centre, Some(layer), Some(id))
        }
    };
    body.push_str(&html_page_body(&workspace.layer, href, &row_href));
    body.push_str("</div></div>");
    if let Some(links) = commands.and_then(|commands| commands.history.as_ref()) {
        body.push_str(&html_timeline(&workspace.timeline, links));
    }
    if let Some(commands) = commands {
        body.push_str(&html_command_box(commands));
    }
    html_document(&workspace.title, home, &body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pill_tones_follow_the_html_rule() {
        assert_eq!(Tone::for_text("Very High"), Tone::Red);
        assert_eq!(Tone::for_text("in_progress"), Tone::Orange);
        assert_eq!(Tone::for_text("Medium"), Tone::Orange);
        assert_eq!(Tone::for_text("closed"), Tone::Green);
        assert_eq!(Tone::for_text("open"), Tone::Blue);
        assert_eq!(Tone::for_priority("H"), Tone::Red);
    }

    #[test]
    fn navigation_follows_the_m1_groups_and_marks_what_exists() {
        let sections = navigation();
        assert_eq!(
            sections
                .iter()
                .map(|section| section.title)
                .collect::<Vec<_>>(),
            vec![
                "Workplace",
                "Research & Engineering",
                "Operations",
                "Plant Management",
                "Quality & Compliance",
                "People & Organization",
                "Environment, Health & Safety",
                "Data & Analytics",
                "AI Pilot",
                "Sales & Value Chain",
                "Finance & Cost",
                "Improvement & Knowledge",
                "Enterprise",
                "System"
            ]
        );
        // Every page the demo can build is in the menu exactly once.
        let mut ids = std::collections::BTreeSet::new();
        for item in sections.iter().flat_map(|section| &section.items) {
            assert!(ids.insert(item.id), "duplicate navigation ID: {}", item.id);
            assert_eq!(item.available, AVAILABLE_PAGES.contains(&item.id));
        }
        for page in AVAILABLE_PAGES {
            assert_eq!(
                sections
                    .iter()
                    .flat_map(|section| &section.items)
                    .filter(|item| item.id == page)
                    .count(),
                1,
                "{page}"
            );
        }
        let text = render_navigation(&sections);
        assert!(text.contains("   Home:\n    * home             Command center\n"));
        assert!(text.contains("   Quality:\n    * processctrl      Control Plan\n"));
        assert!(text.contains("   Risks:\n    * riskmatrix       Risk Matrix\n"));
        assert!(text.contains("   Documents:\n    * documents        Documents\n"));
        assert!(text.contains("   Operations:\n    * operations       Operations\n"));
        assert!(text.contains("    * projects         Projects & tasks\n"));
        // Every entry of the menu can be shown.
        for item in sections.iter().flat_map(|section| &section.items) {
            assert!(item.available, "{} is not built", item.id);
        }
    }

    #[test]
    fn text_renderer_aligns_columns_and_shows_every_part() {
        let page = Page {
            charts: Vec::new(),
            id: "x".to_owned(),
            title: "Title".to_owned(),
            description: "What it is".to_owned(),
            actions: vec![PageAction {
                label: "New".to_owned(),
                command: "do-it".to_owned(),
            }],
            kpis: vec![Kpi {
                label: "Lines".to_owned(),
                value: "2".to_owned(),
                foot: "all".to_owned(),
                tone: Tone::Blue,
            }],
            tables: vec![Table {
                title: "Rows".to_owned(),
                columns: vec!["ID".to_owned(), "Status".to_owned()],
                rows: vec![TableRow {
                    id: "q-1".to_owned(),
                    cells: vec![Cell::Link("q-1".to_owned()), Cell::pill("open")],
                }],
            }],
            detail: Some(DetailPanel {
                title: "Selected".to_owned(),
                fields: vec![("ID".to_owned(), Cell::text("q-1"))],
            }),
            findings: vec![Finding {
                title: "gaps".to_owned(),
                items: vec!["one".to_owned()],
            }],
        };
        assert_eq!(
            render_text(&page),
            "Title\n  What it is\n  Actions: New (do-it)\n  Lines: 2 (all)\n  Rows\n    ID   Status\n    q-1  [open]\n  Selected\n    ID: q-1\n  FINDING: 1 gaps:\n    one\n"
        );
    }
}
