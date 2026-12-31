//! The order of the work on the pages whose guidelines are not with the rest in
//! `guidelines.rs`: the registers and the overviews, page by page.

pub(super) fn steps(page: &str) -> &'static [&'static str] {
    match page {
        "dashboard" => &[
            "Read the figures and charts; they are counted from the other pages.",
            "Press New claim, New nonconformity or New CAPA to record one straight from here.",
            "Press KPIs or Risk matrix to see what a chart is made of.",
        ],
        "partscope" => &[
            "Press New part link to say which part a record belongs to: the part and the record id.",
            "Documents made for a part then hold its own records.",
        ],
        "graph" => &[
            "Click a box or a row to move the centre there and see what names that record and what it names.",
            "Press Prediction to see where the recorded values of a characteristic are heading.",
        ],
        "predictions" => &[
            "Record measured values of a characteristic first; this page works from them.",
            "Read the expected value and its range against the limit; a warning is a reason to look, not a result.",
        ],
        "projectfolder" => &[
            "Press New project folder and give the full path where everything the project makes is to be saved.",
            "The newest record is in use. Press Software to choose the programs whose files go there.",
        ],
        "projects" => &[
            "Press New project with who leads it and by when.",
            "Press Status of the project when it moves on.",
        ],
        "projectteam" => &[
            "Press New project member for each person: the project, the role and what they answer for.",
            "Look for a project in which nobody answers for a part of the work.",
        ],
        "portfolio" => &[
            "Press New program and name the projects that serve its objective.",
            "Press Status of the program when it moves on.",
        ],
        "projectplanning" => &[
            "Press New milestone for each work package or milestone, with its project, WBS code and dates.",
            "Press Status of the milestone as the work goes on; late ones are on Due and overdue.",
        ],
        "projectresources" => &[
            "Press New project resource with what is planned.",
            "Fill in what was used; the page finds the resources used beyond the plan.",
        ],
        "projectrisks" => &[
            "Press New RAID item for each risk, assumption, issue, dependency or change, with its severity, owner and date.",
            "Press Status of the RAID item when it is dealt with; high ones still open are listed.",
        ],
        "research" => &[
            "Press New research topic with its horizon and technology.",
            "Press Status of the research topic when it moves on.",
        ],
        "hypotheses" => &[
            "Press New hypothesis and write what would show it wrong before the experiment.",
            "Record what was seen and press Status of the hypothesis.",
        ],
        "researchknowledge" => &[
            "Press New hypothesis for what is being tested, and New knowledge transfer for what has to be handed over.",
            "Read what is still held by one person.",
        ],
        "development" => &[
            "Press New product development for each product being developed.",
            "Press Status of the product development when it reaches the next stage.",
        ],
        "requirements" => &[
            "Write the project scope and statement with New document.",
            "Press New requirement for each requirement, with its source and priority.",
            "Press Cover requirement to name the characteristic that answers it; read which are not covered.",
        ],
        "concepts" => &[
            "Press New concept review with the concept, the date and what was decided.",
            "Compare concepts criterion by criterion on the Concept selection page.",
        ],
        "dfma" => &[
            "Press New DFMA study with the finding and the saving expected.",
            "Press Status of the DFMA study when the change is made.",
        ],
        "dfa" => &[
            "Press New DFA study with the number of parts and how hard handling and insertion are.",
            "Work on the assembly with most parts and difficulty first; press Status of the DFA study.",
        ],
        "dfm" => &[
            "Press New DFM study for each feature the process cannot make well, with the change proposed.",
            "Press Status of the DFM study when the design takes it up or rejects it.",
        ],
        "drawings" => &[
            "Press New drawing with its number, revision and product.",
            "Press Drawing status to release it, and New BOM item to start the product BOM from it.",
        ],
        "designbom" => &[
            "Press New BOM item for each item of a product, naming what it is part of and its drawing (New drawing).",
            "The Process BOM of operations is drawn from these.",
        ],
        "interfaces" => &[
            "Press New interface for each place where two design elements meet.",
            "Carry every interface into the parameter diagram and the DFMEA; none is guessed.",
        ],
        "pdiagrams" => &[
            "Press New parameter diagram for one design element: inputs, control factors, noise, ideal function and error states.",
            "Take the error states into the DFMEA as failure modes.",
        ],
        "softwarechars" => &[
            "Press New software characteristic with its target and how it is verified.",
            "Press Software characteristic status as it is verified.",
        ],
        "requirementgaps" => &[
            "Press New requirement gap when a requirement was missing, ambiguous or could not be tested.",
            "Name the characteristic it became and press Requirement gap status.",
        ],
        "tolerances" => &[
            "Press New tolerance range for each size range of a table, or import a whole table from a CSV file.",
            "Write a requirement as a size and the table name, for example 4.4 ISO 3302-1 E2, to take its limits from here.",
        ],
        "developmentcontrols" => &[
            "Press New development check with the method, what passes and the outcome.",
            "Keep verification (the output meets the input) apart from validation (the product meets the need).",
        ],
        "apqp" => &[
            "Press New APQP deliverable for each deliverable of a phase, with who and by when.",
            "Press Status of the APQP deliverable; late ones are on Due and overdue.",
        ],
        "bom" => &[
            "Press New configuration item for each specification, BOM or software with its valid revision.",
            "Press Status of the configuration item when a revision is replaced.",
        ],
        "engineeringchanges" => &[
            "Press New engineering change and say what changes, why, which part and whether the customer must approve.",
            "Press Status of the engineering change from assessment to verification.",
            "The page finds changes implemented while the customer's approval is still needed.",
        ],
        "industrialization" => &[
            "Press New tooling item for each tool, mould, gauge or fixture with supplier, date and cost.",
            "Press Status of the tooling item from the order to its use.",
        ],
        "riskmatrix" => &[
            "Press Select cell to see the lines of one severity and occurrence.",
            "Work the lines with the highest action priority first; press PFMEA to edit them.",
        ],
        "risktrajectory" => &[
            "Read how each line's risk number moved since it was first rated.",
            "Press Re-rate line after an action is done, so that the trend shows its effect.",
        ],
        "changeimpact" => &[
            "Pick a characteristic to see what a change to it reaches and what it depends on.",
            "Press New dependency where one characteristic decides another, or Impact as text to copy the result.",
        ],
        "operations" => &[
            "Press New machine for each machine and New order for what has to be made.",
            "Press New maintenance to plan work, and Report downtime when a machine stops.",
            "Press Production or Maintenance for the detail.",
        ],
        "processes" => &[
            "Press New business process for each process with its owner and indicator.",
            "Look for a process with no owner or no indicator.",
        ],
        "processmapping" => &[
            "Press New process map and say its kind (SIPOC, BPMN or turtle) and process.",
            "Press Status of the process map when it is agreed.",
        ],
        "standardwork" => &[
            "Press New standard work with takt time, cycle time and standard stock of an operation.",
            "Where the cycle time is above the takt time the operation cannot keep up.",
        ],
        "processimprovement" => &[
            "Press New process improvement: what is now, what is wanted, who and by when.",
            "Press Status of the process improvement and check that it worked.",
        ],
        "productionbom" => &[
            "Draw it from the product BOM with Derive Process BOM, or add a line with New Process BOM item.",
            "Check that every item of the product BOM is consumed by some operation.",
        ],
        "materialbom" => &[
            "Press New material for each raw material, mixture or semi-finished good with its recipe.",
            "Name the supplier, so that sourcing and traceability find it.",
        ],
        "productionresources" => &[
            "Press New resource requirement for the machines, people, tools and material a product takes.",
            "Give the time per piece where it decides the capacity.",
        ],
        "preventivemaintenance" => &[
            "Press New maintenance to plan preventive work on a machine.",
            "Read when the next breakdown is to be expected and plan before it.",
        ],
        "productionmaintenance" => &[
            "Press Report downtime for each stop and New spare part for the parts the care needs.",
            "Read which machine stops most and has work open.",
        ],
        "servicebom" => &[
            "Press New spare part with its machine, stock on hand and the least to keep.",
            "Order what the page lists as below the least to keep.",
        ],
        "activity" => &[
            "Press New activity for what was made and scrapped, with its date.",
            "Press Trace to claim when an event belongs to a claim; press Correct record for a mistake.",
            "Read what stands out and where the share of scrap is going.",
        ],
        "plants" => &[
            "Press New plant with its code, country and what it makes.",
            "Press Status of the plant when it changes.",
        ],
        "plantstructure" => &[
            "Press New work center for each area, line, cell or work center, saying what it is part of.",
            "Use the same names in the production and maintenance records.",
        ],
        "plantplanning" => &[
            "Press New capacity plan with the capacity and the demand of a line.",
            "The page finds demand above the capacity; press Status of the capacity plan.",
        ],
        "facilities" => &[
            "Press New facility for each building or utility with what it consumes.",
            "Compare the consumption over time before planning savings.",
        ],
        "plantbom" => &[
            "Press New plant structure item to say what each part of a plant consists of.",
            "Start from the plant and go down level by level.",
        ],
        "equipmentbom" => &[
            "Press New equipment BOM item for each component of a machine.",
            "Name the machine as it is recorded, and keep its critical parts on Service BOM & spares.",
        ],
        "toolingbom" => &[
            "Press New tooling BOM item for each component of a tool or fixture.",
            "Use it to order parts and to know what a repair touches.",
        ],
        "plantmaterial" => &[
            "Press New material link: what goes from where to where, and by what.",
            "Follow the links to see where a stop of one place stops another.",
        ],
        "productcontrols" => &[
            "Give each characteristic of the product its requirement and control; this page collects them.",
            "A characteristic with no control is a gap: add it on Control Plan.",
        ],
        "audits" => &[
            "Press New audit with its kind, area, auditor and the major findings.",
            "Record each finding as a nonconformity or CAPA, then press Status of the audit.",
        ],
        "nonconformities" => &[
            "Press New nonconformity with what, where found and how many.",
            "Decide the disposition (correct the record), then press Status of the nonconformity.",
        ],
        "capa" => &[
            "Press New CAPA with the problem, its source, who and by when.",
            "After the action, record whether it was effective, and only then close it with Status of the CAPA.",
        ],
        "functions" => &[
            "Press New function for what the product or process has to do.",
            "The failure modes of the FMEA are the ways a function fails; press Function status when it changes.",
        ],
        "failuremodes" => &[
            "Press New failure mode with its characteristic and effect, then New cause.",
            "Press Open 8D when it has happened. Work the worst risk numbers first.",
        ],
        "effects" => &[
            "Read what the failure modes lead to, how severe it is and whether the risk went down.",
            "Press New failure mode to add one with its effect.",
        ],
        "causes" => &[
            "Press New cause under a failure mode, with its type and prevention.",
            "Press Rate cause to give occurrence and detection, then add actions for the worst.",
        ],
        "prevention" => &[
            "Press New cause to add a cause with what prevents it.",
            "Press Re-rate occurrence when a prevention has changed how often the cause happens.",
        ],
        "detection" => &[
            "Press New control for a control that finds a cause, then Link to cause.",
            "Press Name the gauge, and check that the gauge is fit on the MSA page.",
        ],
        "actions" => &[
            "Press New action on a PFMEA line with who and by when.",
            "Press Change status as it goes on, then Re-rate line to see its effect.",
        ],
        "pokayoke" => &[
            "Press New poka-yoke against a failure mode: how it prevents or detects.",
            "Press Poka-yoke status as it is built and proven.",
        ],
        "evidence" => &[
            "Press Add evidence to record the proof of an action or control, with its date and reference.",
            "Press Validation to see the stages of the tests.",
        ],
        "validation" => &[
            "Press New validation test and Set stage as it moves through the product stages.",
            "Press Validate to record the outcome, Add evidence for the proof and Re-rate line for the effect.",
        ],
        "instructions" => &[
            "The instructions are written from the characteristics, prevention, checks and reactions recorded.",
            "Add what is missing on those pages, then record who was trained on the Training page.",
        ],
        "toolvalidation" => &[
            "Press New tool validation: why, on how many parts, what was found and whether it is released.",
            "A tool that is not released should not make product.",
        ],
        "learningcases" => &[
            "Press New learning case: what failed, why, how it was found, what was done and what to keep.",
            "Read the cases of the same failure mode before new work.",
        ],
        "reviewschedules" => &[
            "Press New review with its kind, date and who holds it.",
            "Press Review status when it is held; overdue ones are on Due and overdue.",
        ],
        "fmeateam" => &[
            "Press New team member with role and area.",
            "Press Team member status when someone joins or leaves the work.",
        ],
        "fmeaprojects" => &[
            "Press New FMEA project with its analyses and owner.",
            "Press FMEA project status as it goes on.",
        ],
        "aar" => &[
            "Soon after an event press New after action review: expected, happened, why, keep, change and who follows up.",
            "Press After action review status when the follow-up is done.",
        ],
        "knowhowreuse" => &[
            "Press New reuse of know-how each time it is used again, and say whether it worked.",
            "Enter a saving only with the evidence for it.",
        ],
        "problementries" => &[
            "Press New step entry with the problem, the step as the problem names it and what was found.",
            "The steps are read together on Problem solving.",
        ],
        "problemhypotheses" => &[
            "Press New possible cause and say how it will be tested.",
            "Press Status of the possible cause; confirm it only with evidence.",
        ],
        "problemevidence" => &[
            "Press New piece of evidence: the record, the problem and whether it speaks for or against a cause.",
            "Only what a person accepted counts.",
        ],
        "failurecatalog" | "failurecatalogproduction" | "failurecatalogmaintenance" | "failurecatalogquality" | "failurecatalogdesign" | "failurecatalogehs" | "failurecataloglogistics" => &[
            "Press New catalog failure to tell a failure once: what fails, what it causes, the usual cause and severity.",
            "Press Use in FMEA to take a pattern into a characteristic, or Correct pattern to fix it.",
            "Press Failure modes (FMEA) to see what the FMEA holds.",
        ],
        "validationtests" => &[
            "Press New validation plan or New test plan.",
            "Read what failed and what has no result yet.",
        ],
        "validationplans" => &[
            "Press New validation plan: what is validated, how far and what has to be met.",
            "Press Status of the validation plan when the results are in.",
        ],
        "testplans" => &[
            "Press New test plan with method, standard, sample size and acceptance criterion.",
            "Agree the criterion before the test, then press Status of the test plan.",
        ],
        "verificationplans" => &[
            "Press New verification record: the requirement, the method, the date and the outcome.",
            "A requirement with no record is not yet verified.",
        ],
        "testresults" => &[
            "Press Receiving inspection for a delivery, or Check a sample for visual and measured checks.",
            "Open a nonconformity for what failed.",
        ],
        "methodresults" => &[
            "Press New method result for each value measured: the method, the test, the amount taken and the response.",
            "The verdicts are on Analytical method validation.",
        ],
        "cleaningsamples" => &[
            "Press New cleaning swab with the sampling position, the changeover and what was found.",
            "The verdicts are on Cleaning validation.",
        ],
        "documents" => &[
            "Press New controlled document with its code, revision, owner and location.",
            "Press Status of the controlled document when it is released or withdrawn.",
        ],
        "qms" => &[
            "Press New QMS statement for the policy, each objective and the scope.",
            "Give each the next review date; press Status of the QMS statement.",
        ],
        "qmsdocuments" => &[
            "Press New document revision with what changed, when and by whom.",
            "Release the document on the Documents page.",
        ],
        "qmsapprovals" => &[
            "Press New approval for each review, approval or publication, with the person, date and outcome.",
            "A document with no approval is not released.",
        ],
        "qmsrecords" => &[
            "Press New retention rule: the record, the years, the place, who gets it and how it is disposed of.",
            "Follow the longest demand of law and customer.",
        ],
        "qmssystem" => &[
            "Press New QMS process with the clause of the standard, the owner and the indicator.",
            "Look for a process with no owner or indicator.",
        ],
        "departmentdocs" => &[
            "Press Load usual documents to start from a usual list, then New document for your own.",
            "Say who makes each, who needs it and how often.",
        ],
        "communications" => &[
            "Press New communication with the date, who wrote, to whom and the message.",
            "Name the identity of a record in the text, so that the message belongs to it.",
        ],
        "communicationtimeline" => &[
            "Bring mail in from files with the Container menu (Import e-mail), or press New note.",
            "Read what was told of each record; press Status of the message when it is answered.",
        ],
        "compliance" => &[
            "Press New compliance requirement with its source, reference, market and evidence.",
            "Press Status of the compliance requirement; the page lists those not met and those without evidence.",
        ],
        "managementreview" => &[
            "Press Management review with what was looked at, decided and what follows.",
            "Press PESTEL or SWOT to bring the surroundings into the review.",
        ],
        "people" => &[
            "Press New employee with department and position.",
            "Press Status of the employee when someone joins, leaves or is away.",
        ],
        "roles" => &[
            "Press New role: what it answers for, what it may decide and who stands in.",
            "A role with no deputy stops when one person is away.",
        ],
        "onboarding" => &[
            "Press New onboarding case with the person, the kind and the date.",
            "Press Status of the onboarding case when the checklist is done.",
        ],
        "skillsmatrix" => &[
            "Press New skill rating: the person, the skill and the level from 0 to 4.",
            "Rate again after training; the newest rating counts.",
        ],
        "qualificationmatrix" => &[
            "Press New skill rating for what a person can do and New certification for a passed assessment.",
            "Compare who can, who passed and who was only trained.",
        ],
        "coveragematrix" => &[
            "Press New employee with a shift and New skill rating for what each can do.",
            "Read where only one person can do a task alone, and plan a second.",
        ],
        "trainingneeds" => &[
            "Press New training need: the person, the skill and by when.",
            "After the training record whether it worked, then press Status of the training need.",
        ],
        "knowledgetransfer" => &[
            "Press New knowledge transfer for knowledge only one person holds, with who takes it over and by when.",
            "Press Status of the knowledge transfer when the second can do it alone.",
        ],
        "education" => &[
            "Press New learning path: the courses that lead into a role and their hours.",
            "Add the courses on Courses & sessions.",
        ],
        "courses" => &[
            "Press New course with its sessions, trainer and date.",
            "Press Status of the course when it has been held.",
        ],
        "training" => &[
            "Press Work instructions to see which revision each part or process has.",
            "Record the training there; a new revision marks who has to train again.",
        ],
        "practicaltraining" => &[
            "Press New practical training with the person, mentor, task and date.",
            "Press Status of the practical training when the mentor is satisfied.",
        ],
        "certifications" => &[
            "Press New certification with what was assessed, the result and when it renews.",
            "Renew before the next date; due ones are on Due and overdue.",
        ],
        "waste" => &[
            "Press Record waste to say what became of a scrap report and its measured mass.",
            "Press Production to report scrap, or Operations for the machines.",
        ],
        "materialbalance" => &[
            "Record what was received and issued, and the mass of scrap, on their pages.",
            "Read what is in stock and where the mass went; pieces and kilograms are not converted.",
        ],
        "safety" => &[
            "Press New safety event for each hazard, near miss, incident or accident, soon after it.",
            "Press Status of the safety event; severe ones not closed are listed.",
        ],
        "safetyprevention" => &[
            "Press New safety measure against a hazard; prefer removing it over warnings and protective equipment.",
            "Press Status of the safety measure when it is in place.",
        ],
        "environment" => &[
            "Press New environmental aspect with the activity, significance and owner.",
            "Give each significant aspect an objective; those without are listed.",
        ],
        "emergencies" => &[
            "Press New emergency scenario: what could happen, whom to call and when it is next looked at.",
            "Practise it and record the drill on Emergency plans, drills & contacts.",
        ],
        "emergencyplans" => &[
            "Press New emergency drill with the scenario, date, outcome and next drill.",
            "Change the plan where the drill did not work.",
        ],
        "datacatalog" => &[
            "Press New dataset with owner, source, classification and how long it is kept.",
            "A dataset with no owner is the first to fix.",
        ],
        "masterdata" => &[
            "Press New master data mapping: a term, the system and the key there.",
            "Use one meaning for one term across systems.",
        ],
        "dataquality" => &[
            "Press New data quality check: the rule, the dataset, the date and the outcome.",
            "Follow a failed check to where the data comes from.",
        ],
        "dataintegration" => &[
            "Press New data source: its kind, direction, how often and who answers.",
            "Record a source here before relying on its data.",
        ],
        "sensors" => &[
            "Press New sensor with what it measures, where it is and when it is calibrated next.",
            "Press Status of the sensor; faulty ones are listed.",
        ],
        "sensorguidelines" => &[
            "Press New sensing guideline for a characteristic: method, sampling rate and accuracy.",
            "The accuracy has to be fine enough for the tolerance.",
        ],
        "telemetry" => &[
            "Press New signal with its sensor, quality and how often it comes.",
            "Do not decide on a signal the page lists as not to be trusted.",
        ],
        "automation" => &[
            "Press New automation candidate: how it is done now and how ready it is (0 to 5).",
            "Press Status of the automation candidate when it is taken up or dropped.",
        ],
        "automationflows" => &[
            "Press New automation workflow: what starts it, the systems and the owner.",
            "Give each workflow its exceptions on Exceptions, fallback & recovery.",
        ],
        "automationexceptions" => &[
            "Press New automation exception: what can go wrong, what happens then and who answers.",
            "Every workflow needs a way back to work by hand.",
        ],
        "twins" => &[
            "Press New digital twin with its physical counterpart and data source.",
            "Press Status of the digital twin when it is used or retired.",
        ],
        "twinmodels" => &[
            "Press New twin model version with the method and outcome of its validation and its known limits.",
            "Use a model only inside what it was validated for.",
        ],
        "twinscenarios" => &[
            "Press New twin scenario: the assumption and what the model expects.",
            "Record what was seen and press Status of the twin scenario.",
        ],
        "twincomparison" => &[
            "Press New twin scenario with what is expected, and fill in what was observed.",
            "Compare the two tables to see how far the predictions can be relied on.",
        ],
        "kpi" => &[
            "Pick a figure to see how it is counted and from which records.",
            "Press Set target to give what is wanted; the figure is then judged against it.",
        ],
        "aipilot" => &[
            "Read the proposed next steps, most important first; each names the command that does it.",
            "Press New requirement or New document to add what is missing. An external AI may propose; a person decides.",
        ],
        "aidata" => &[
            "Press New AI data permission: which data, what for, who authorized it and its classification.",
            "Press Status of the AI data permission; an authorization with nobody named is listed.",
        ],
        "aiprediction" => &[
            "Record measured values first; the page works from them.",
            "Read the range as well as the expected value; a wide range means little is known.",
        ],
        "aioperations" => &[
            "Work the list of what is waiting for somebody, from the top.",
            "Open the record on its own page to act on it.",
        ],
        "aiscenarios" => &[
            "Press New alternative with its benefit and risk.",
            "Compare them and press Status of the alternative when one is chosen.",
        ],
        "aidocuments" => &[
            "Press New AI draft for a document an AI helped with.",
            "Nothing holds until a person has reviewed it; name the reviewer and press Status of the AI draft.",
        ],
        "aiactions" => &[
            "Press New AI proposal with what was proposed.",
            "Record who decided and what came of it, then press Status of the AI proposal.",
        ],
        "aimonitoring" => &[
            "Read how often later values fell inside the predicted range.",
            "If they often fall outside, do not rely on the prediction for that characteristic.",
        ],
        "sales" => &[
            "Press New lead with customer, value, who follows and by when.",
            "Press Status of the lead as it moves on.",
        ],
        "quotations" => &[
            "Press New quotation with product, quantity, price and whether it is feasible.",
            "Press Status of the quotation when it is sent, won or lost.",
        ],
        "contracts" => &[
            "Press New contract review and write what is asked for and what is a risk.",
            "Accept only what can be met, then press Status of the contract review.",
        ],
        "service" => &[
            "Press New service case for each warranty, service or return case, with its cost.",
            "Press Status of the service case; open a claim where the defect needs analysis.",
        ],
        "suppliers" => &[
            "Press New supplier with code, rating, delivery quality and certificate.",
            "The page lists suppliers rated C or blocked and late deliveries; press Status of the supplier.",
        ],
        "supplychain" => &[
            "Press New sourcing line: material, supplier, lead time and whether it is the only source.",
            "Plan a second source for what has only one.",
        ],
        "demandplanning" => &[
            "Press New demand plan line with product, period and planned demand.",
            "Fill in the actual demand afterwards to see how good the plan was.",
        ],
        "procurement" => &[
            "Press New purchase order with supplier, material, quantity, price and due date.",
            "Press Status of the purchase order when it arrives; late ones are on Due and overdue.",
        ],
        "supplyrisk" => &[
            "Press New supply risk with supplier, severity and who acts.",
            "Press Status of the supply risk when it is dealt with.",
        ],
        "logistics" => &[
            "Press New storage location with its capacity and how much is used.",
            "The page finds locations holding more than they can.",
        ],
        "logisticsbom" => &[
            "Press New kit item for what each kit or packed unit consists of.",
            "Use it to check a packed unit before it leaves.",
        ],
        "packaging" => &[
            "Press New packaging specification: container, pieces, material and handling.",
            "Press Status of the packaging specification when it is agreed with the customer.",
        ],
        "reverselogistics" => &[
            "Press New return of goods: customer, product, quantity, reason and disposition.",
            "Press Status of the return of goods when it is processed.",
        ],
        "transport" => &[
            "Press New shipment with carrier, route and, if it matters, the packaging.",
            "Press Status of the shipment as it goes; conditions are recorded on Transport conditions & cold chain.",
        ],
        "delivery" => &[
            "Press New delivery with its delivery note, customer and order and pieces.",
            "Read what is still to be delivered; press Customers for the orders.",
        ],
        "finance" => &[
            "Press New budget line, New investment, New cost entry or New investor to record each.",
            "Compare planned with actual before the next period.",
        ],
        "budgets" => &[
            "Press New budget line with period, kind, area and planned amount.",
            "Fill in what was spent; lines over the plan are listed.",
        ],
        "investments" => &[
            "Press New investment with the amount and what it is to save a year.",
            "Press Status of the investment, and check later that the saving is shown.",
        ],
        "investors" => &[
            "Press New investor with round, amount asked and committed.",
            "Press Status of the investor and note what comes next.",
        ],
        "costs" => &[
            "Press New cost entry with date, category (failure, appraisal, prevention), amount and reference.",
            "The totals are on Cost of quality & of poor quality.",
        ],
        "costmodels" => &[
            "Press New cost model with material, work, machine, overheads and price per piece.",
            "Read the break-even table; products priced below cost are listed.",
        ],
        "costofquality" => &[
            "Press New cost entry for each cost of failure, appraisal or prevention.",
            "Compare prevention and appraisal with what failures cost; scrap is in pieces, with no price guessed.",
        ],
        "costreduction" => &[
            "Press New cost variance with the standard and the actual figure.",
            "Press Status of the cost variance when the action has taken effect.",
        ],
        "improvement" => &[
            "Press New improvement for each idea, lesson or improvement project with its benefit.",
            "Press Status of the improvement and check the benefit afterwards.",
        ],
        "pdca" => &[
            "Press New PDCA cycle for one problem.",
            "Press Status of the PDCA cycle as it goes from plan to act.",
        ],
        "a3" => &[
            "Press New A3 report: background, now, wanted, causes, countermeasures and follow-up.",
            "Press Status of the A3 report when the follow-up shows the result.",
        ],
        "dmaic" => &[
            "Press New DMAIC project with its metric and baseline.",
            "Press Status of the DMAIC project after each phase.",
        ],
        "doe" => &[
            "Press New experiment with factors, levels and runs, planned before running.",
            "Write the finding and press Status of the experiment; work out main effects on Analyses.",
        ],
        "pestel" => &[
            "Press New PESTEL factor for each outside factor.",
            "Press SWOT to turn what matters into opportunities and threats.",
        ],
        "swot" => &[
            "Press New SWOT item for strengths and weaknesses inside, opportunities and threats outside.",
            "Press PESTEL for the outside factors, and act on what the review picks.",
        ],
        "methods" => &[
            "Press New method: when it is the right one and what it takes and gives.",
            "Look here before choosing how to work on a problem.",
        ],
        "enterprise" => &[
            "Press New entity for the group, each company, plant and department and what it is part of.",
            "Start at the top and go down.",
        ],
        "enterprisestrategy" => &[
            "Press New objective with its perspective, target, owner and date.",
            "Press Status of the objective as it goes on.",
        ],
        "enterprisegovernance" => &[
            "Press New governance policy with owner, approver and next review.",
            "Press Status of the governance policy when it is approved or withdrawn.",
        ],
        "enterprisecapabilities" => &[
            "Press New business process, New entity or New plant to fill the picture.",
            "Look for processes done in several places in different ways.",
        ],
        "enterpriseperformance" => &[
            "Press New objective and keep the current figure up to date.",
            "Read the costs and whether the emergencies have been practised.",
        ],
        "enterprisecontent" => &[
            "Press New template with its kind, revision, owner and location.",
            "Press Status of the template when a revision is released.",
        ],
        "contentapplicability" => &[
            "Press New content release to say which revision applies at which sites, or New template.",
            "A site with no release still works with the old content.",
        ],
        "contentrelease" => &[
            "Press New content release with revision, date and sites.",
            "Press Status of the content release when the rollout is done.",
        ],
        "administration" => &[
            "Press New department with code, manager and site.",
            "Use these departments for people and documents.",
        ],
        _ => &[],
    }
}
