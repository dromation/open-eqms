//! The guidelines: for every page of the menu what it is for, the steps of the work on it and
//! what each of its buttons asks for. What a page is for and what its forms ask come from the
//! page and the forms themselves, so they cannot fall behind; only the order of the work is
//! written here. Nothing is stored.

use super::super::*;
use super::operations::{action, table};
use crate::actions::{action_click, page_link, ActionClick};
use crate::view_model::{navigation, Cell, Page, PageAction, Table, TableRow, AVAILABLE_PAGES};

/// The rules of good engineering practice, in general words: the topic, the rule and the pages
/// of the program where the work is done. A guide, not a requirement of any standard.
const ENGINEERING: &[(&str, &str, &str)] = &[
    ("Requirements first", "Write each requirement so it can be checked: a quantity, a limit and how it is verified. Give every requirement a source (customer, regulation, standard, own).", "Requirements"),
    ("One chain from need to control", "Keep the chain requirement, characteristic, design element or process step, risk, control, measurement. A characteristic with no control, or a control with no characteristic, is a gap.", "System Characteristics, Control Plan"),
    ("Design for manufacture and assembly", "Review each design element for how it is made, held, measured and assembled before the design is released: fewer parts, fewer tight tolerances, features that can be measured.", "Design Elements, DFMEA"),
    ("Tolerances and drawings", "Tolerance only what the function needs. State the datums and the way of measuring on the drawing. Check the stack of tolerances of mating parts and record the result.", "Drawings, Tolerance stack"),
    ("Risk before release", "Rate the risk of the design (DFMEA) and of the process (PFMEA) before release. Work the highest severity and the highest risk first, add actions with an owner and a date, and re-rate after they are done. Do not accept a high severity by a good detection alone.", "DFMEA, PFMEA, Risk ranking"),
    ("Measure before you control", "A characteristic is controlled only with a gauge that is fit for it. Study the gauge first (type 1 and Gage R&R): under 10 % of the tolerance is good, 10 to 30 % may be accepted with a reason, over 30 % is not fit.", "MSA, Detection"),
    ("Capability", "Show the capability from a stable process: a chart in control first, then Cpk. 1.33 is the usual minimum for a normal characteristic and a higher one for a safety or regulated one; the customer's value governs.", "SPC"),
    ("Verify and validate", "Verification shows the output meets the input (the drawing, the specification). Validation shows the product meets the need of the user in its use. Plan both before the work, with acceptance criteria, and keep the results.", "Test plans, Validation plans"),
    ("Reviews at the stages", "Review the design at the stages of the plan (concept, design freeze, verification, transfer) with people of the functions concerned. Record who, what was decided and what remains open.", "Project planning, Reviews"),
    ("Change control", "Change nothing released without a change record: what and why, which characteristics, risks, documents and parts it touches, who approves it. Re-verify what the change touches.", "Engineering changes, Change impact"),
    ("Transfer to production", "Pass the design to production with the process flow, control plan, instructions, gauges and training. Show a process run at rate before the first delivery.", "Process flow, Control Plan, Qualification"),
    ("Medical device design controls", "For a medical device keep the design file as ISO 13485 7.3 asks: plan, inputs, outputs, reviews, verification, validation, transfer, changes. Manage the risk through the life of the device as ISO 14971 asks, and tie each hazard to a control and a verification.", "Medical device file (Project documents), DFMEA"),
    ("Equipment and measuring devices", "Qualify the equipment (installation, operation, performance) before it makes product. Calibrate each measuring device to a standard that can be traced, at the interval it needs, and act on what was measured with a device found out of tolerance.", "Calibration, Tool validation, Qualification, Maintenance"),
    ("Lessons learned", "When a failure reaches the customer or the line, find its cause, correct the FMEA and the control plan for the same characteristic, and write what was learned for the next design.", "8D, Lessons learned"),
];

/// What holds on every page.
const HOW_TO_WORK: &[&str] = &[
    "Open a page from the menu on the left, or from the areas of the simple view.",
    "Press a button of the page to record something. Fields not marked optional must be filled.",
    "Click a line of a table to see that record and what belongs to it.",
    "Nothing is erased. A wrong record is corrected, and the old entry stays in the history.",
    "Any page can be made into a PDF report (Container menu, or the foot of the browser page).",
    "Save a copy of the container (Container menu) to keep or move what you recorded.",
    "Press Guide on any page to read what that page is for and how to work on it.",
];

/// The order of the work on the pages that have one. A page not named here is described by
/// what its buttons do.
fn written_steps(page: &str) -> &'static [&'static str] {
    match page {
        "home" => &[
            "Read the list of what needs attention; the most severe is first.",
            "Follow the link of a line to the record that needs work.",
            "In an empty container, start with Design elements or Process Flow, then add characteristics.",
        ],
        "designelements" => &[
            "Add the product and its parts as design elements.",
            "Then add the characteristics of each part on System Characteristics.",
        ],
        "systemchars" => &[
            "Press New characteristic and give its requirement, for example the size and its limits.",
            "Press Assign to subject to say which part or process step carries it.",
            "Add a dependency when one characteristic decides another.",
        ],
        "processflow" => &[
            "Add the process steps in the order they happen.",
            "Assign the characteristics to the step that makes or checks them.",
            "Go on to Control Plan and PFMEA.",
        ],
        "pfmea" | "dfmea" => &[
            "Press New risk for a characteristic: what can fail, the effect and its severity.",
            "Add causes, then the prevention and detection controls of each cause.",
            "Open Risk ranking to see what to work on first.",
            "Add actions for the worst lines and follow them in the Action tracker.",
            "After an action is done, re-rate the line.",
        ],
        "processctrl" => &[
            "Press New control for each characteristic of the process: how, how many, how often.",
            "Say what to do when the result is not OK.",
            "Name the gauge of a control on the Detection page (Name the gauge).",
        ],
        "spc" => &[
            "Define the characteristic with its limits (System Characteristics), and plan its control (Control Plan).",
            "Record the gauge that measures it (New gauge).",
            "Pick the characteristic and press Measure: type the part or batch and the reading, then Enter.",
            "Read the chart and what it found; look into every point outside the limits.",
            "Pick the chart that fits: subgroups of 3 to 5 (Xbar-R), larger ones (Xbar-S), counts of defects (c chart), and, with Out of filled in when the value is recorded, p, np or u charts.",
            "Press PDF report, or Batch report for one batch.",
        ],
        "msa" => &[
            "Record the gauge first (New gauge).",
            "Type 1 study: measure one reference part many times to judge the gauge alone.",
            "Measure study: several appraisers measure several parts several times (Gage R&R).",
            "Attribute study: appraisers judge parts OK or not OK, compared with the known truth.",
            "Click a study to read its result, then press PDF report.",
        ],
        "layouts" => &[
            "Open any page with records and press Layouts: it is shown at once in the first layout that suits it, with the other layouts below.",
            "Click another layout to show the same records with it: a summary, cards, a sheet to sign, a board, a cross table, a checklist, a compact list.",
            "Press New view, pick the layout and the page, and, if you want only some records, a filter (a column and the value it contains); the view is saved and laid out anew from the records every time.",
            "Press PDF report to make the layout a document: a record sheet or a checklist for a review, a summary for a meeting.",
        ],
        "software" => &[
            "Press Use the programs found to take in the programs installed on this computer (CAD, spreadsheet, calculation, electronics), or New program, its kind, and Choose... the file that starts yours (in the browser type its full path). It is kept as a record; the paths are those of this computer.",
            "Press Open <program> to start it: on Windows its window is placed on the right of the screen and this window on the left (docking), so the documentation stays open here and the drawing or the spreadsheet opens there. Set Place beside this window to no in the record to keep the windows where they are. Open-EQMS only starts the program; it does not read its files.",
            "Enter a file in the record to have it opened with the program, or give another file: program-open <record> <file>. What the program saves goes to the subfolder of its kind in the project folder.",
            "An AI connected to the program can start a program you have chosen but cannot add or change one.",
        ],
        "analyses" => &[
            "Open any page with at least three records and press Analyses: it is worked out at once with the first method that suits the table, with the other methods below.",
            "Click another method to work the same records out with it: describe the numbers, try two columns against each other, compare groups, follow a result over several columns, find the main effects of a two-level experiment, weigh requirements against characteristics (QFD), stack tolerances, rank options on weighted criteria, make a Pareto, see how concentrated the shares are.",
            "Press New run, pick the method and the page, and the columns, the weights (Cost:-2, Quality:3: a minus means lower is better) or a filter; the run is saved and worked out anew from the records every time.",
            "Read the notes under the result: every method says what it does not say. Under the figures the records they are worked out from are listed, each a link.",
            "Press PDF report to keep the result as a document; its foot names the page and the position of the records, and verify-report finds it again from them.",
        ],
        "charts" => &[
            "Open any page with records and press Charts: it is drawn at once, with the templates that suit it below.",
            "Click another template to draw the same records with it.",
            "Press New chart, pick the columns and give it a name to keep it; it is drawn anew from the records every time.",
            "Click a box of a diagram to read its record.",
        ],
        "uncertainty" => &[
            "Press New uncertainty component for each source: name the measurement it belongs to and how its value is given (certificate, limits, resolution, repeatability).",
            "Enter the tolerance width on one component to see what is left of it.",
            "Read the shares: reduce the largest component first.",
        ],
        "acceptancesampling" => &[
            "Press New sampling plan: what is inspected, the pieces taken and the most that may be defective.",
            "Enter the share of defective that is good and the share that is poor, to see how often each is accepted.",
            "Where a plan lets poor lots through, look at the smallest plan beside it.",
        ],
        "kano" => &[
            "Ask each respondent two questions about a feature: how they take it if the product has it, and if it lacks it.",
            "Press New Kano answer for each pair of answers; name the feature the same way every time.",
            "Read the category, then better and worse: what must be there comes before what delights.",
        ],
        "conceptselection" => &[
            "Choose one concept as the datum and list the criteria that matter.",
            "Press New concept score for each concept and criterion: better, the same or worse than the datum.",
            "Look at what a leading concept is worse at before choosing it: the sum hides it.",
        ],
        "makebuy" => &[
            "Press New make-or-buy case with the cost per piece and the fixed cost of both ways.",
            "Enter the pieces expected to see the two totals.",
            "Capacity, quality, supply risk and know-how are not in the figure: decide with them in view.",
        ],
        "linebalancing" => &[
            "Press New work element for each piece of work: its line, station and seconds.",
            "Give the takt time on one element of the line to see the stations that are over it.",
            "Move work from the slowest station and watch the balance.",
        ],
        "classification" => &[
            "Press New classification: give the id of the record and its level. Choose the level by who may be sent it.",
            "A record with no classification counts as internal: it is in nothing made for a partner or an outside party.",
            "Every report, document and export asks who it is for: owner, inside, partner or outside.",
        ],
        "markets" => &[
            "Press New market for each market you are in or want to enter.",
            "On the compliance page, say for each requirement which market it applies to and name the evidence.",
            "Read the gaps: requirements of a market with no evidence, or not marked compliant.",
        ],
        "voc" => &[
            "Press New customer need and write it in the customer's words, with its importance from 1 to 5.",
            "Turn each need into a requirement and say how it is measured; the page lists those that are not.",
            "Weigh requirements against characteristics on the Analyses page (QFD).",
        ],
        "valueanalysis" => &[
            "Press New function and its cost for each function of the product, with its importance and cost.",
            "Read the value index: below 1 the function costs more than its share of importance.",
            "Ask of each such function how it could be provided for less, or whether it is needed.",
        ],
        "dvpr" => &[
            "Press New verification test for each requirement: the test, its acceptance criterion and samples.",
            "Press Status of the verification test as it runs; name the report with Correct record.",
            "A test past its due date appears on Due and overdue.",
        ],
        "standardprofiles" => &[
            "Press New standard profile with its designation, stock length, mass and price.",
            "Name the source and date of the figures: a price without them is listed.",
            "Design from these before asking for a special section.",
        ],
        "profilecutting" => &[
            "Press New part cut from a profile: the profile, the length of one piece and the pieces.",
            "Enter the cut width to allow for the saw.",
            "Read the stock lengths to buy, the offcut and the cost.",
        ],
        "kanban" => &[
            "Press New kanban loop with the demand per day, the days to replenish and the container.",
            "Enter the cards in use to see loops with too few or too many.",
            "Reduce the replenishment time before adding cards.",
        ],
        "criticality" => &[
            "Press New criticality rating for each piece of equipment.",
            "Say what its failure does to safety, quality and delivery, and whether something can take over.",
            "Analyse the class A equipment first on the Reliability-centred maintenance page.",
        ],
        "rcm" => &[
            "Press New RCM item for one machine and one way it fails.",
            "Answer the questions; the page proposes a kind of task.",
            "Write the task and its interval with Correct record; a person decides.",
        ],
        "guides" => &[
            "Find the work instruction of your function in the table at the foot of the page: its steps, the evidence and when each is done.",
            "Press New instruction step for each attempt at a step: the program, the instruction, the step number and its evidence.",
            "When an attempt fails, add the next one: the earlier ones stay as the record of the loop.",
        ],
        "calibration" => &[
            "Check which gauge is due; the page lists the next date of each.",
            "Press Calibration to record the result and when the next one is due.",
            "A gauge that is not in service should not be used for measuring.",
        ],
        "claims" => &[
            "Press New claim as soon as a customer reports a problem.",
            "Work through the steps in order and mark each with Step status.",
            "Add the cause and the team members.",
            "Press Issue notice to tell the line, and Record decision for the claims team.",
            "Press 8D when the problem needs a full analysis.",
            "Close the claim when the answer is given and the lessons are written down.",
        ],
        "lessons" => &[
            "Record a reported problem on Claims and close it with what was learned.",
            "Press New lesson and give the claim id: add the escape point, containment, other lines checked, documents updated, the check that it worked and where it applies.",
            "Before new work, look at Seen before and at the lessons of the same defect.",
            "Set the status as the actions go on; make an outdated lesson obsolete.",
        ],
        "productlife" => &[
            "Press New product lifecycle for each product and name it as the orders, service cases and claims name it.",
            "Move its status as it goes on: introduction, ramp up, steady production, end of life notice, service only, withdrawn.",
            "At the notice write until when an order is taken and until when spare parts and service are given.",
            "Read what is still open before a product is withdrawn.",
        ],
        "stagegates" => &[
            "Enter the cost model of the product first, on Product & process costing.",
            "At each gate press New gate review: the gate, the decision and the cost model it was taken on.",
            "The figures of that day are kept; read where they have moved since and whether the decision still holds.",
        ],
        "knowhow" => &[
            "Press New know-how record: the problem, the cause, the action, the evidence and where it applies; name the lesson or claim it came from and the skill it takes.",
            "Move its status as it is proven: observation, hypothesis, evidence, confirmed cause, verified action, lesson learned, reusable.",
            "Rate people in the skills matrix, so the page can say who can apply it and what depends on one person.",
            "Each time it is used again, add a reuse of know-how and say whether it worked.",
            "Mark it superseded when something better replaces it.",
        ],
        "methodvalidation" => &[
            "Press New analytical method and enter what the method has to meet.",
            "Press New method result for each value measured: the test, the amount taken and what was found.",
            "Read the verdicts; too few values means that nothing is said yet.",
        ],
        "cleaningvalidation" => &[
            "Press New cleaning limit for a change from one product to the next on the same equipment.",
            "Press New cleaning swab for what each swab found.",
            "Click a changeover to see its swabs.",
        ],
        "qualification" => &[
            "Press New qualification for each stage done: the equipment or process, the kind, DQ, IQ, OQ or PQ, the date and the outcome.",
            "Read in the second table where each subject stands, and what happened since it last passed.",
        ],
        "coldchain" => &[
            "Press New transport reading for each condition measured on a shipment, with the allowed range.",
            "Read in the second table where each shipment stands and which excursion still needs a decision.",
        ],
        "transportvalidation" => &[
            "Press New validation for each packaging qualification, temperature mapping or route validation.",
            "Name the packaging or route as the shipments name it, so that they are checked against it.",
        ],
        "excursions" => &[
            "Press New assessment after an excursion, with the decision, the reason and who decided.",
            "The latest assessment of a shipment is shown on Transport conditions & cold chain.",
        ],
        "processvalidation" => &[
            "Press New process, then on Critical attributes & parameters name what is critical and the characteristic measured for it.",
            "Enter each run on Qualification batches; the values recorded for the characteristics are read here by themselves.",
        ],
        "processparameters" => &[
            "Press New critical item for each critical quality attribute and process parameter of a process.",
            "Name the characteristic as it is entered, so that its recorded values are followed on Process validation.",
        ],
        "qualificationbatches" => &[
            "Press New qualification batch for each run, with its date and outcome.",
            "The batches passed one after another are counted on Process validation.",
        ],
        "systemvalidation" => &[
            "Press New system for each digital system that touches a regulated process, and rate its impact.",
            "Enter what was tested and checked on System assurance records; then read here what each system still lacks.",
        ],
        "systemassurance" => &[
            "Press New assurance record for each test, check, approval or change of a system, with its date, outcome and evidence.",
            "The state of each system is on Computerized system validation.",
        ],
        "oee" => &[
            "Press New shift time and cycle time for each machine: the shift length, the breaks and the ideal cycle time, per product where it differs.",
            "On Production report each shift with the pieces made, scrap with its date, and on Maintenance the stops; then read here day by day.",
        ],
        "objecttimeline" => &[
            "Click a product, line, work order or machine in the first table.",
            "Click a lane to see it alone, and an event to see what else happened that day.",
            "Events tied to the same thing did not for that reason cause each other.",
        ],
        "claimtimeline" => &[
            "Pick the claim: the page gathers what the records tie to it by work order, line, product and machine.",
            "Give production orders, material issues, stops, shifts and measurements their work order, line and date, so they can be found.",
            "Pick a lane to see one field of work alone; pick an event to see why it is there and what else happened that day.",
            "Treat what came before as something to check, not as the cause.",
        ],
        "problemsolving" => &[
            "Press New problem, choose the method, and write what is seen, where and on which day.",
            "On Problem steps write what was found, naming the step as the table names it.",
            "Add the possible causes and how each is tested.",
            "Pick a related record and accept it as evidence, saying for or against which cause.",
            "Set a cause to confirmed only when evidence supports it, then mark the reviews of FMEA, control plan and instructions, and close.",
        ],
        "resilience" => &[
            "Rate people in the skills matrix, name the skill of each know-how, enter purchase orders with their material and production orders with their machine.",
            "Read what stands alone first: nothing or only one.",
            "Plan the second: a training need, a knowledge transfer, another supplier or machine.",
        ],
        "duedates" => &[
            "Give records a date (due, next, review by) and somebody responsible.",
            "Work the overdue list from the top, the oldest first; open the record on its page and set its status.",
            "Write page duedates 2026-12-31 in the command box to see how things will stand on a day.",
        ],
        "eightd" => &[
            "Press New 8D for the failure mode or claim.",
            "Write the steps D0 to D8 with Write step.",
            "Find the root cause with Add analysis (5-Why and 6M).",
            "Update the PFMEA, then close the 8D.",
        ],
        "why" => &[
            "Open the 8D the question belongs to.",
            "Ask why until the answer is something you can change.",
            "Name that answer as the root cause.",
        ],
        "ishikawa" => &[
            "Open the 8D the diagram belongs to.",
            "Add the possible causes under man, machine, method, material, measurement, environment.",
            "Check each against facts before you call it the cause.",
        ],
        "ppap" => &[
            "Add the part (New PPAP part).",
            "Open a submission for it with the level the customer asks for.",
            "Set each of the elements as the documents become ready.",
            "Record the customer's answer with Submission result.",
        ],
        "production" => &[
            "Press New order for what has to be made.",
            "Each shift, record what was made (Report shift) and the scrap (Report scrap).",
            "Move the order on with Order status.",
        ],
        "projectdocs" => &[
            "Enter the records of the project on the pages of its phases: requirements, design elements, FMEA, process flow, control plan, tests.",
            "Press Make all documents: a file of every document is written in a folder for each phase, with its PDF.",
            "Click a document to see what it will hold; Make this document writes only that one.",
            "After records change, the state says out of date; make the documents again.",
            "The folder is project-documents beside the project file, or the one named with make-documents --folder=<folder>.",
            "Press Register forms once: every official form gets a controlled document record with its code (FRM-PD-nn, FRM-PP-nn), revision and QMS process. Issue, revise and approve a form on the Documents pages (a revision and an approval are records); the block of control at the top of each document shows form, process, revision, issue date, revision date, issued, reviewed and approved by, and status.",
            "To make the PPAP documents of a submission for its level: open PPAP, show the submission and press Make PPAP documents. What is given for an element (Set element, file) is copied; the rest is made from the records with a PDF, the Part Submission Warrant from the submission, and one binder PDF holds what is submitted.",
            "For a medical device: press Make medical device file. It makes the twelve documents of the device file (intended use, design plan, inputs and outputs, risk management, verification, validation, transfer, changes, device master record, equipment and measuring devices, labelling and traceability, complaints and post-market) from the records, each as an official form with a PDF.",
            "For a supplier who submits by PPAP: enter the part and its submission on PPAP, then click the submission in Packages for suppliers and press Make supplier package.",
        ],
        "meetings" => &[
            "Add a meeting item for every problem raised, with who is responsible and the plan date.",
            "Close the item when it is done and say how it went.",
        ],
        "maintenance" => &[
            "Record the machines on Operations.",
            "Press New maintenance to plan work or to record a failure.",
            "Move it on with Maintenance status.",
        ],
        "customers" => &[
            "Add the customer with a code.",
            "Add their sales orders and move each on with Sales order status.",
        ],
        "inventory" => &[
            "Press Receive lot when material comes in, with its batch.",
            "Press Issue lot when it goes to production.",
        ],
        "prospects" | "salesoverview" => &[
            "Add a company you want to win (New prospect) with the next step and its date.",
            "Add leads and quotations and keep their status up to date.",
            "When they order, press Make a customer.",
        ],
        _ => super::guide_steps::steps(page),
    }
}

/// Buttons whose forms say little of what happens next.
fn written_button(label: &str) -> Option<&'static str> {
    Some(match label {
        "Measure" => "Opens measuring: pick the gauge, type the part or batch, then one reading after another.",
        "Measure study" => "Asks for the gauge (record one first), appraisers, parts and trials, then takes the readings in turn.",
        "Type 1 study" => "Asks for the gauge (record one first) and the reference part, then takes its readings one by one.",
        "Attribute study" => "Asks for appraisers, parts and trials; first say what each part really is, then judge OK or Not OK.",
        "PDF report" => "Asks of what, then makes a PDF report of it.",
        "Batch report" => "Asks which part or batch, then makes a PDF report of its values.",
        _ => return None,
    })
}

/// What the buttons of a page lead to, in words, for a page with no written steps.
fn steps_from_buttons(actions: &[PageAction]) -> Vec<String> {
    if actions.is_empty() {
        return vec![
            "Nothing is typed here. The page is worked out from what is recorded on other pages."
                .to_owned(),
            "Click a line of a table to see its details.".to_owned(),
        ];
    }
    let mut steps = Vec::new();
    for action in actions {
        let label = action.label.as_str();
        if label.starts_with("New ") {
            steps.push(format!("Press {label} and fill in the form."));
        }
    }
    steps.push("Click a line of a table to see its details.".to_owned());
    for action in actions {
        let label = action.label.as_str();
        if label.to_lowercase().contains("status") {
            steps.push(format!("Press {label} when the record moves on."));
        }
    }
    if actions
        .iter()
        .any(|action| action.label == "Correct record")
    {
        steps.push(
            "A mistake is not erased: press Correct record; the old entry stays in the history."
                .to_owned(),
        );
    }
    steps
}

/// The title the menu gives a page.
fn menu_title(page: &str) -> Option<&'static str> {
    navigation()
        .into_iter()
        .flat_map(|section| section.items)
        .find(|item| item.id == page)
        .map(|item| item.title)
}

fn numbered(key: &str, steps: impl Iterator<Item = String>) -> Vec<TableRow> {
    steps
        .enumerate()
        .map(|(index, step)| TableRow {
            id: format!("{key}:{}", index + 1),
            cells: vec![Cell::text((index + 1).to_string()), Cell::text(step)],
        })
        .collect()
}

impl DemoApp {
    /// `select` is a page id (a step of it may follow after a colon); without one, or with
    /// an id that is no page, the list of all pages.
    pub fn page_guidelines(&mut self, select: Option<&str>) -> Result<Page, String> {
        let asked = select.and_then(|text| text.split(':').next());
        match asked {
            Some(id) if id != "guidelines" => match self.page(id, None) {
                Ok(page) => Ok(self.guidelines_of(id, page)),
                Err(_) => Ok(all_guidelines()),
            },
            _ => Ok(all_guidelines()),
        }
    }

    fn guidelines_of(&mut self, id: &str, page: Page) -> Page {
        // Some buttons only come with a picked record.
        let mut actions = page.actions.clone();
        let first = page.first_row();
        if let Some(row) = &first {
            if let Ok(picked) = self.page(id, Some(row)) {
                for action in picked.actions {
                    if !actions.iter().any(|known| known.label == action.label) {
                        actions.push(action);
                    }
                }
            }
        }
        let written = written_steps(id);
        let steps = if written.is_empty() {
            steps_from_buttons(&actions)
        } else {
            written.iter().map(|step| (*step).to_owned()).collect()
        };
        let buttons = actions
            .iter()
            .enumerate()
            .map(|(index, action)| TableRow {
                id: format!("{id}:b{}", index + 1),
                cells: vec![
                    Cell::text(action.label.clone()),
                    Cell::text(match written_button(&action.label) {
                        Some(said) => said.to_owned(),
                        None => self.what_a_button_does(id, first.as_deref(), &action.command),
                    }),
                ],
            })
            .collect::<Vec<_>>();
        let mut tables: Vec<Table> = vec![table(
            "How to work here",
            &["Step", "What to do"],
            numbered(id, steps.into_iter()),
        )];
        if !buttons.is_empty() {
            tables.push(table(
                "Buttons of this page",
                &["Button", "What it does or asks for"],
                buttons,
            ));
        }
        Page {
            id: "guidelines".to_owned(),
            title: format!("Guidelines: {}", menu_title(id).unwrap_or(&page.title)),
            description: page.description,
            actions: vec![
                action("Open the page", &format!("page {id}")),
                action("All guidelines", "page guidelines"),
            ],
            kpis: Vec::new(),
            charts: Vec::new(),
            tables,
            detail: None,
            findings: Vec::new(),
        }
    }

    fn what_a_button_does(&mut self, page: &str, first: Option<&str>, command: &str) -> String {
        if let Some((target, _)) = page_link(command) {
            return match menu_title(&target) {
                Some(title) => format!("Opens the page {title}."),
                None => "Shows the same page in this other way.".to_owned(),
            };
        }
        let button = match action_click(command) {
            ActionClick::Form(button) => button,
            ActionClick::Workspace => return "Shows the object workspace.".to_owned(),
            ActionClick::Prefill(_) => {
                return "Puts the command in the command line: complete it and press Enter."
                    .to_owned()
            }
            _ => return "Shows the result as text.".to_owned(),
        };
        let design = page.starts_with("dfmea");
        // Some forms only open for a picked record.
        let (form, lead) = match self.easy_form(None, button, design) {
            Ok(form) => (form, ""),
            // What is missing before the form can be filled in.
            Err(why) => match first.and_then(|id| self.easy_form(Some(id), button, design).ok()) {
                Some(form) => (form, "Click a line first. "),
                None => return format!("Before it can be used: {why}."),
            },
        };
        let fields = form.fields();
        let named = |required: bool| {
            fields
                .iter()
                .filter(|field| field.required == required)
                .map(|field| field.label.trim_end_matches(" (optional)"))
                .collect::<Vec<_>>()
                .join("; ")
        };
        let (required, optional) = (named(true), named(false));
        let asks = match (required.is_empty(), optional.is_empty()) {
            (false, false) => format!("Asks for: {required}. Optional: {optional}."),
            (false, true) => format!("Asks for: {required}."),
            (true, false) => format!("Optional: {optional}."),
            (true, true) => "Runs at once.".to_owned(),
        };
        format!("{lead}{asks}")
    }
}

/// How to work at all, and the guidelines of every page of the menu.
fn all_guidelines() -> Page {
    let pages = navigation()
        .into_iter()
        .flat_map(|section| {
            let title = section.title;
            section
                .items
                .into_iter()
                .filter(|item| item.id != "guidelines" && AVAILABLE_PAGES.contains(&item.id))
                .map(move |item| TableRow {
                    id: item.id.to_owned(),
                    cells: vec![
                        Cell::Link(item.id.to_owned()),
                        Cell::text(item.title),
                        Cell::text(title),
                        Cell::text(item.area),
                    ],
                })
        })
        .collect::<Vec<_>>();
    Page {
        id: "guidelines".to_owned(),
        title: "Guidelines".to_owned(),
        description: "How to work: the general rules, and for every page what it is for, the steps and what its buttons ask for.".to_owned(),
        actions: Vec::new(),
        kpis: Vec::new(),
        charts: Vec::new(),
        tables: vec![
            table(
                "How to work",
                &["Step", "What to do"],
                numbered("all", HOW_TO_WORK.iter().map(|step| (*step).to_owned())),
            ),
            table(
                "Engineering practice",
                &["Topic", "Rule of practice", "Where in the program"],
                ENGINEERING
                    .iter()
                    .enumerate()
                    .map(|(index, (topic, rule, place))| TableRow {
                        id: format!("engineering:{}", index + 1),
                        cells: vec![Cell::text(*topic), Cell::text(*rule), Cell::text(*place)],
                    })
                    .collect(),
            ),
            table(
                "Pages (click one to read its guidelines)",
                &["Id", "Page", "Section", "Area"],
                pages,
            ),
            table(
                "About",
                &["Program", "Terms"],
                vec![TableRow {
                    id: "about:1".to_owned(),
                    cells: vec![
                        Cell::text("Open-EQMS"),
                        Cell::text(crate::brand::COPYRIGHT),
                    ],
                }],
            ),
        ],
        detail: None,
        findings: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_its_own_steps_and_names_only_its_buttons() {
        let mut app = DemoApp::new();
        for line in crate::tests::QUALITY_SCENARIO.lines() {
            crate::cli::run_command(&mut app, &crate::cli::split_command_line(line).unwrap());
        }
        let mut wrong = Vec::new();
        for item in navigation().into_iter().flat_map(|section| section.items) {
            if item.id == "guidelines" {
                continue;
            }
            let steps = written_steps(item.id);
            if steps.is_empty() {
                wrong.push(format!("{}: no steps", item.id));
                continue;
            }
            let Ok(page) = app.page(item.id, None) else {
                continue;
            };
            // Some buttons only come with a picked record.
            let mut actions = page.actions.clone();
            if let Some(Ok(picked)) = page.first_row().map(|row| app.page(item.id, Some(&row))) {
                actions.extend(picked.actions);
            }
            for step in steps {
                for (at, _) in step.match_indices("Press ") {
                    let named = &step[at + 6..];
                    // These two come only once a study, view or program is picked.
                    let known = ["PDF report", "Open <program>"]
                        .iter()
                        .copied()
                        .chain(actions.iter().map(|action| action.label.as_str()))
                        .any(|label| named.starts_with(label));
                    if !known {
                        wrong.push(format!("{}: Press {named}", item.id));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
