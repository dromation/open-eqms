//! Page View Models built from the characteristics model, laid out like the owner's Open
//! FMEA HTML application (header and actions, KPI cards, a main table, a detail panel for
//! the selected record, findings). Every record is read through the Query Engine.

use super::control_plan::NEEDS_CONTROL;
use super::*;
use crate::eight_d_model::{step_property, ANALYSIS_ENTRY_TYPE, EIGHT_D_TYPE, STEPS, STEP_TITLES};
use crate::fmea_model::{
    action_priority, rpn, rpn_level, ACTION_TYPE, FAILURE_CAUSE_TYPE, FAILURE_MODE_TYPE,
};
use crate::quality_model::CONTROL_TYPE;
use crate::view_model::{Cell, DetailPanel, Finding, Kpi, Page, PageAction, Table, TableRow, Tone};

mod activity;
mod analyses;
mod attribute;
mod catalog;
mod charts;
mod claims;
mod claimtimeline;
mod command_center;
mod controls;
mod customers;
mod dashboard;
mod department_docs;
mod design;
mod design_sheets;
mod documents;
mod due;
mod elements;
mod evidence;
mod flow_sheets;
mod fmea;
mod fmea_extra;
mod graph;
mod guide_sheet;
mod guide_steps;
mod guidelines;
mod insights;
mod inventory;
mod knowhow;
mod kpi;
mod lab_validation;
mod layouts;
mod lessons;
mod lifecycle;
mod meetings;
mod method_sheets;
mod metrology;
mod msa;
mod objecttimeline;
mod oee;
mod operations;
mod overviews;
mod ppap;
mod predictions;
mod problem_solving;
mod problemsolving;
mod process_flow;
mod process_validation;
mod project;
mod project_folder;
mod qualification_state;
mod records;
mod register_insights;
mod registers;
mod resilience;
mod software;
mod spc;
mod strategy;
mod system_validation;
mod transport_validation;
mod type1;
mod waste;

fn by_id(rows: Vec<Row>) -> BTreeMap<String, Row> {
    rows.into_iter().map(|row| (row.id.clone(), row)).collect()
}

fn grouped(rows: Vec<Row>, field: &str) -> BTreeMap<String, Vec<Row>> {
    let mut grouped = BTreeMap::<String, Vec<Row>>::new();
    for row in rows {
        if let Some(owner) = row.text(field) {
            grouped.entry(owner).or_default().push(row);
        }
    }
    grouped
}

fn field(row: Option<&Row>, name: &str) -> String {
    row.and_then(|row| row.text(name)).unwrap_or_default()
}

fn rating(row: &Row, name: &str) -> u8 {
    row.number(name).unwrap_or(0.0) as u8
}

fn kpi(label: &str, value: usize, foot: &str, tone: Tone) -> Kpi {
    Kpi {
        label: label.to_owned(),
        value: value.to_string(),
        foot: foot.to_owned(),
        tone,
    }
}

use fmea::FmeaView;
use spc::SpcView;

impl DemoApp {
    /// One line per failure cause, like the HTML version's FMEA table. The analysis is one;
    /// where a cause lies says which view shows it: a design cause is a DFMEA line, every
    /// other cause a PFMEA line.
    pub fn page_fmea(&mut self, design: bool, select: Option<&str>) -> Result<Page, String> {
        self.page_fmea_view(design, FmeaView::Table, select)
    }

    /// The same lines as a table, a structure tree, a ranking or the actions on them.
    fn page_fmea_view(
        &mut self,
        design: bool,
        view: FmeaView,
        select: Option<&str>,
    ) -> Result<Page, String> {
        let name = if design { "DFMEA" } else { "PFMEA" };
        self.ensure_metadata_registered()?;
        let assignments = by_id(rows(&self.query_quality(ASSIGNMENT_TYPE, None, None)?));
        let characteristics = by_id(rows(&self.query_quality(
            CHARACTERISTIC_TYPE,
            None,
            None,
        )?));
        let subjects = by_id(rows(&self.query_quality(SUBJECT_TYPE, None, None)?));
        let controls = by_id(rows(&self.query_quality(CONTROL_TYPE, None, None)?));
        let modes = by_id(rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?));
        let causes = rows(&self.query_quality(FAILURE_CAUSE_TYPE, None, None)?)
            .into_iter()
            .filter(|cause| (field(Some(cause), "cause_type") == "design") == design)
            .collect::<Vec<_>>();
        let actions = grouped(rows(&self.query_quality(ACTION_TYPE, None, None)?), "cause");

        let mut table_rows = Vec::new();
        let mut lines = Vec::new();
        let mut high = 0;
        let mut open_lines = 0;
        let mut open_actions = 0;
        let mut high_without_action = Vec::new();
        for cause in &causes {
            let mode = modes.get(&field(Some(cause), "failure_mode"));
            let assignment = assignments.get(&field(mode, "assignment"));
            let severity = mode.map(|mode| rating(mode, "severity")).unwrap_or(0);
            let (occurrence, detection) = (rating(cause, "occurrence"), rating(cause, "detection"));
            let priority = action_priority(severity, occurrence, detection)
                .map(String::from)
                .unwrap_or_else(|| "?".to_owned());
            let score = rpn(severity, occurrence, detection);
            let status = field(Some(cause), "status");
            let cause_actions = actions.get(&cause.id).map(Vec::as_slice).unwrap_or(&[]);
            let done = cause_actions
                .iter()
                .filter(|action| {
                    matches!(
                        field(Some(action), "status").as_str(),
                        "completed" | "closed"
                    )
                })
                .count();
            let open = cause_actions
                .iter()
                .filter(|action| {
                    matches!(
                        field(Some(action), "status").as_str(),
                        "open" | "in_progress"
                    )
                })
                .count();
            open_actions += open;
            if priority == "H" {
                high += 1;
                let live = cause_actions
                    .iter()
                    .any(|action| field(Some(action), "status") != "cancelled");
                if !live && status != "closed" {
                    high_without_action.push(format!(
                        "{} {}",
                        cause.id,
                        field(Some(cause), "cause")
                    ));
                }
            }
            if status != "closed" {
                open_lines += 1;
            }
            let subject_id = field(assignment, "subject");
            let place = field(subjects.get(&subject_id), "name");
            let characteristic = field(
                characteristics.get(&field(assignment, "characteristic")),
                "name",
            );
            let technique = field(
                controls.get(&field(Some(cause), "detection_control")),
                "technique",
            );
            lines.push(fmea::FmeaLine {
                id: cause.id.clone(),
                subject_id,
                place: place.clone(),
                assignment_id: field(mode, "assignment"),
                characteristic: characteristic.clone(),
                requirement: field(assignment, "requirement"),
                mode_id: field(Some(cause), "failure_mode"),
                mode: field(mode, "mode"),
                effect: field(mode, "effect"),
                cause: field(Some(cause), "cause"),
                prevention: field(Some(cause), "prevention"),
                detection_control: technique.clone(),
                severity,
                occurrence,
                detection,
                rpn: score,
                priority: priority.clone(),
                actions: cause_actions.to_vec(),
            });
            table_rows.push(TableRow {
                id: cause.id.clone(),
                cells: vec![
                    Cell::Link(cause.id.clone()),
                    Cell::text(place),
                    Cell::text(characteristic),
                    Cell::text(field(mode, "mode")),
                    Cell::text(field(mode, "effect")),
                    Cell::text(severity.to_string()),
                    Cell::text(field(Some(cause), "cause")),
                    Cell::text(occurrence.to_string()),
                    Cell::text(field(Some(cause), "prevention")),
                    Cell::text(technique),
                    Cell::text(detection.to_string()),
                    Cell::text(score.to_string()),
                    Cell::pill(rpn_level(score)),
                    Cell::Pill(priority.clone(), Tone::for_priority(&priority)),
                    Cell::pill(status.clone()),
                    Cell::text(format!("{done}/{}", cause_actions.len())),
                ],
            });
        }

        // A part, an item or a failure mode stands for its first line.
        let selected = match select {
            Some(id) => {
                let line = lines
                    .iter()
                    .find(|line| line.id == id)
                    .or_else(|| lines.iter().find(|line| line.holds(id)))
                    .ok_or_else(|| format!("{id} is not a {name} line"))?;
                causes.iter().find(|cause| cause.id == line.id)
            }
            None => causes.first(),
        };
        let linked = match selected {
            Some(cause) => {
                let mode = modes.get(&field(Some(cause), "failure_mode"));
                self.linked_characteristics(&field(mode, "assignment"))?
            }
            None => Vec::new(),
        };
        let detail = selected.map(|cause| {
            let mode = modes.get(&field(Some(cause), "failure_mode"));
            let control = controls.get(&field(Some(cause), "detection_control"));
            let mut fields = vec![
                ("Cause".to_owned(), Cell::text(field(Some(cause), "cause"))),
                (
                    "Cause type".to_owned(),
                    Cell::text(field(Some(cause), "cause_type")),
                ),
                (
                    "Failure mode".to_owned(),
                    Cell::Link(field(Some(cause), "failure_mode")),
                ),
                (
                    "Effect".to_owned(),
                    Cell::text(format!(
                        "{} ({} effect)",
                        field(mode, "effect"),
                        field(mode, "effect_level")
                    )),
                ),
                (
                    "Prevention".to_owned(),
                    Cell::text(field(Some(cause), "prevention")),
                ),
                (
                    "Detection control".to_owned(),
                    match control {
                        Some(control) => Cell::text(format!(
                            "{} {} ({}, sample {}, {})",
                            control.id,
                            field(Some(control), "method"),
                            field(Some(control), "technique"),
                            field(Some(control), "sample_size"),
                            field(Some(control), "frequency")
                        )),
                        None => Cell::pill("not linked"),
                    },
                ),
            ];
            for action in actions.get(&cause.id).map(Vec::as_slice).unwrap_or(&[]) {
                fields.push((
                    format!("Action {}", action.id),
                    Cell::text(format!(
                        "{} ({}, due {}, {})",
                        field(Some(action), "title"),
                        field(Some(action), "responsible"),
                        field(Some(action), "due"),
                        field(Some(action), "status")
                    )),
                ));
            }
            fields.extend(
                linked
                    .iter()
                    .map(|(label, text)| (label.clone(), Cell::text(text.clone()))),
            );
            DetailPanel {
                title: format!("Selected line {}", cause.id),
                fields,
            }
        });

        let table = match view {
            FmeaView::Table => Table {
                title: format!("{name} lines"),
                columns: [
                    "ID",
                    if design { "Element" } else { "Step" },
                    "Characteristic",
                    "Failure mode",
                    "Effect",
                    "S",
                    "Cause",
                    "O",
                    "Prevention",
                    "Detection",
                    "D",
                    "RPN",
                    "Level",
                    "AP",
                    "Status",
                    "Actions",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            },
            FmeaView::Structure => fmea::structure_tree(name, &lines),
            FmeaView::Ranking => fmea::risk_ranking(name, &lines),
            FmeaView::Actions => fmea::action_tracker(name, &lines),
        };

        Ok(Page {
charts: Vec::new(),
            id: view.page_id(design),
            title: match view {
                FmeaView::Table => name.to_owned(),
                other => format!("{name}: {}", other.title().to_ascii_lowercase()),
            },
            description: if design {
                "Design causes: failure modes, risk (RPN and AIAG-VDA Action Priority), controls and actions."
            } else {
                "Process, material, people and outside causes: failure modes, risk (RPN and AIAG-VDA Action Priority), controls and actions."
            }
            .to_owned(),
            actions: fmea::page_actions(design, view),
            kpis: vec![
                kpi("FMEA lines", causes.len(), "failure causes rated", Tone::Blue),
                kpi("AP High", high, "need action", Tone::Red),
                kpi("Open lines", open_lines, "not closed", Tone::Orange),
                kpi("Open actions", open_actions, "open or in progress", Tone::Orange),
            ],
            tables: vec![table],
            detail,
            findings: if high_without_action.is_empty() {
                Vec::new()
            } else {
                vec![Finding {
                    title: "AP H without an action".to_owned(),
                    items: high_without_action,
                }]
            },
        })
    }

    /// Builds one page by its navigation id and draws it as text, for the current state or
    /// for a past one (`at` is a history position or a transaction, as in `--as-of`).
    pub fn show_page(
        &mut self,
        id: &str,
        select: Option<&str>,
        at: Option<&str>,
    ) -> Result<String, String> {
        let page = self.page_at(id, select, at)?;
        Ok(format!(
            "{}{}",
            self.view_note(at)?,
            crate::view_model::render_text(&page)
        ))
    }

    /// One page View Model for the current state or a past one. Every record the page reads
    /// goes through the Query Engine at that point.
    pub fn page_at(
        &mut self,
        id: &str,
        select: Option<&str>,
        at: Option<&str>,
    ) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        self.with_view(at, |app| app.page(id, select))
    }

    /// Builds one page View Model by its navigation id.
    pub fn page(&mut self, id: &str, select: Option<&str>) -> Result<Page, String> {
        let mut page = match (id, select) {
            ("home", None) => self.page_command_center()?,
            (view, select) if FmeaView::of(view).is_some() => {
                let (design, view) = FmeaView::of(view).expect("just checked");
                self.page_fmea_view(design, view, select)?
            }
            (view, select) if SpcView::of(view).is_some() => {
                self.page_spc_view(SpcView::of(view).expect("just checked"), select)?
            }
            ("guidelines", select) => self.page_guidelines(select)?,
            ("projectdocs", select) => self.page_project_documents(select)?,
            ("kpi", select) => self.page_kpi(select)?,
            ("dashboard", _) => self.page_dashboard()?,
            ("charts", select) => self.page_charts(select)?,
            ("layouts", select) => self.page_layouts(select)?,
            ("analyses", select) => self.page_analyses(select)?,
            ("software", select) => self.page_software(select)?,
            ("lessons", select) => self.page_lessons(select)?,
            ("claimtimeline", select) => self.page_claim_timeline(select)?,
            ("objecttimeline", select) => self.page_object_timeline(select)?,
            ("methodvalidation", select) => self.page_method_validation(select)?,
            ("qualification", select) => self.page_qualification(select)?,
            ("oee", select) => self.page_oee(select)?,
            ("systemvalidation", select) => self.page_system_validation(select)?,
            ("processvalidation", select) => self.page_process_validation(select)?,
            ("coldchain", select) => self.page_transport_conditions(select)?,
            ("cleaningvalidation", select) => self.page_cleaning_validation(select)?,
            ("problemsolving", select) => self.page_problem_solving(select)?,
            ("resilience", _) => self.page_resilience()?,
            ("duedates", select) => self.page_due_dates(select)?,
            ("knowhow", select) => self.page_know_how(select)?,
            ("productlife", select) => self.page_product_life(select)?,
            ("uncertainty", select) => self.page_uncertainty(select)?,
            ("acceptancesampling", select) => self.page_acceptance_sampling(select)?,
            ("stagegates", select) => self.page_stage_gates(select)?,
            ("projectfolder", select) => self.page_project_folder(select)?,
            ("graph", select) => self.page_graph(select)?,
            ("predictions", select) => self.page_predictions(select)?,
            ("msa", select) => self.page_msa(select)?,
            ("operations", select) => self.page_operations(select)?,
            ("claims", select) => self.page_claims(select)?,
            ("activity", select) => self.page_activity(select)?,
            ("production", select) => self.page_production(select)?,
            ("meetings", select) => self.page_meetings(select)?,
            ("customers", select) => self.page_customers(select)?,
            ("inventory", select) => self.page_inventory(select)?,
            ("departmentdocs", select) => self.page_department_documents(select)?,
            ("testresults", select) => self.page_test_results(select)?,
            ("calibration", select) => self.page_calibration(select)?,
            ("delivery", select) => self.page_delivery(select)?,
            ("managementreview", select) => self.page_management_review(select)?,
            ("pestel", select) => self.page_analysis("pestel", select)?,
            ("swot", select) => self.page_analysis("swot", select)?,
            ("waste", select) => self.page_waste(select)?,
            (page, select) if crate::catalog_model::is_catalog_page(page) => {
                self.page_failure_catalog(page, select)?
            }
            ("maintenance", select) => self.page_maintenance(select)?,
            ("instructions", select) => self.page_instructions(select)?,
            ("training", select) => self.page_training(select)?,
            ("processctrl", select) => self.page_control_plan(select)?,
            ("eightd", select) => self.page_eight_d(select)?,
            ("why", select) => self.page_five_why(select)?,
            ("ishikawa", select) => self.page_ishikawa(select)?,
            ("riskmatrix", select) => self.page_risk_matrix(select)?,
            ("risktrajectory", select) => self.page_risk_trajectory(select)?,
            ("changeimpact", select) => self.page_change_impact(select)?,
            ("evidence", select) => self.page_evidence(select)?,
            ("validation", select) => self.page_validation(select)?,
            ("requirements", select) => self.page_requirements(select)?,
            ("ppap", select) => self.page_ppap(select)?,
            ("functions", select) => self.page_functions(select)?,
            ("pokayoke", select) => self.page_poka_yoke(select)?,
            (page, _) if overviews::OVERVIEWS.contains(&page) => self.page_overview(page)?,
            (page, select) if crate::registers_model::register_of_page(page).is_some() => {
                self.page_register(page, select)?
            }
            ("drawings", select) => self.page_drawings(select)?,
            ("designbom", select) => self.page_design_bom(select)?,
            ("productionbom", select) => self.page_process_bom(select)?,
            ("aipilot", select) => self.page_ai_pilot(select)?,
            ("actions", select) => self.page_actions(select)?,
            ("systemchars", select) => self.page_system_characteristics(select)?,
            ("processflow", select) => self.page_process_flow(select)?,
            ("failuremodes", select) => self.page_failure_modes(select)?,
            ("effects", select) => self.page_effects(select)?,
            ("causes", select) => self.page_causes(select)?,
            ("prevention", select) => self.page_prevention_controls(select)?,
            ("detection", select) => self.page_detection_controls(select)?,
            ("home", Some(_)) => return Err("the home page has no selection".to_owned()),
            (other, _) => {
                return Err(format!(
                    "there is no page {other}; the pages are: {}",
                    crate::view_model::AVAILABLE_PAGES.join(", ")
                ))
            }
        };
        charts::offer(id, &mut page);
        layouts::offer(id, &mut page);
        analyses::offer(id, &mut page);
        Ok(page)
    }
}

impl DemoApp {
    /// The Control Plan: one row per control of an active assignment, and one row for each
    /// active assignment without a control; the detail shows what the PFMEA says about it.
    pub fn page_control_plan(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let active = Predicate::Not(Box::new(Predicate::Exists {
            field: "ended_at".to_owned(),
        }));
        let assignments = rows(&self.query_quality(ASSIGNMENT_TYPE, None, Some(active))?);
        let characteristics = by_id(rows(&self.query_quality(
            CHARACTERISTIC_TYPE,
            None,
            None,
        )?));
        let subjects = by_id(rows(&self.query_quality(SUBJECT_TYPE, None, None)?));
        let controls = grouped(
            rows(&self.query_quality(CONTROL_TYPE, None, None)?),
            "assignment",
        );
        let modes = grouped(
            rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?),
            "assignment",
        );
        let causes = grouped(
            rows(&self.query_quality(FAILURE_CAUSE_TYPE, None, None)?),
            "detection_control",
        );

        let mut table_rows = Vec::new();
        let mut gaps = Vec::new();
        let mut gauge_findings = Vec::new();
        let mut controlled = 0;
        let mut control_count = 0;
        for assignment in &assignments {
            let characteristic = characteristics.get(&field(Some(assignment), "characteristic"));
            let class = field(characteristic, "significance");
            let step = field(subjects.get(&field(Some(assignment), "subject")), "name");
            let requirement = match (
                assignment.text("requirement"),
                characteristic.and_then(|row| row.text("unit")),
            ) {
                (Some(requirement), Some(unit)) => format!("{requirement} {unit}"),
                (Some(requirement), None) => requirement,
                (None, _) => String::new(),
            };
            let base = |cells: Vec<Cell>| {
                let mut row = vec![
                    Cell::Link(assignment.id.clone()),
                    Cell::text(step.clone()),
                    Cell::text(field(characteristic, "name")),
                    if class.is_empty() || class == "none" {
                        Cell::text("")
                    } else {
                        Cell::pill(class.clone())
                    },
                    Cell::text(requirement.clone()),
                ];
                row.extend(cells);
                row
            };
            match controls.get(&assignment.id) {
                Some(list) => {
                    controlled += 1;
                    control_count += list.len();
                    for control in list {
                        let gauge = match self.control_gauge(control) {
                            None => Cell::text(""),
                            Some((gauge, None)) => Cell::text(format!("{gauge} (not readable)")),
                            Some((gauge, Some(asset))) => {
                                let status = field(Some(&asset), "status");
                                if status != "in_service" {
                                    gauge_findings.push(format!(
                                        "{} uses {gauge} {} ({status})",
                                        control.id,
                                        field(Some(&asset), "identity_label")
                                    ));
                                }
                                Cell::Pill(
                                    format!("{gauge} {}", status.replace('_', " ")),
                                    if status == "in_service" {
                                        Tone::Green
                                    } else {
                                        Tone::Red
                                    },
                                )
                            }
                        };
                        table_rows.push(TableRow {
                            id: assignment.id.clone(),
                            cells: base(vec![
                                Cell::Link(control.id.clone()),
                                Cell::text(field(Some(control), "method")),
                                Cell::text(field(Some(control), "technique")),
                                Cell::text(field(Some(control), "sample_size")),
                                Cell::text(field(Some(control), "frequency")),
                                Cell::text(field(Some(control), "reaction")),
                                gauge,
                            ]),
                        });
                    }
                }
                None => {
                    if NEEDS_CONTROL.contains(&class.as_str()) {
                        gaps.push(format!(
                            "{} {} [{class}] @ {step}",
                            assignment.id,
                            field(characteristic, "name")
                        ));
                    }
                    table_rows.push(TableRow {
                        id: assignment.id.clone(),
                        cells: base(vec![Cell::pill("no control")]),
                    });
                }
            }
        }

        let selected = match select {
            Some(id) => Some(
                assignments
                    .iter()
                    .find(|assignment| assignment.id == id)
                    .ok_or_else(|| format!("{id} is not an active assignment"))?,
            ),
            None => assignments.first(),
        };
        let detail = selected.map(|assignment| {
            let characteristic = characteristics.get(&field(Some(assignment), "characteristic"));
            let mut fields = vec![
                (
                    "Characteristic".to_owned(),
                    Cell::text(field(characteristic, "name")),
                ),
                ("Kind".to_owned(), Cell::text(field(characteristic, "kind"))),
                (
                    "Requirement".to_owned(),
                    Cell::text(field(Some(assignment), "requirement")),
                ),
                (
                    "Role".to_owned(),
                    Cell::text(field(Some(assignment), "role")),
                ),
                (
                    "Last value".to_owned(),
                    Cell::text(field(Some(assignment), "value")),
                ),
            ];
            let assignment_modes = modes.get(&assignment.id).map(Vec::as_slice).unwrap_or(&[]);
            fields.push((
                "PFMEA failure modes".to_owned(),
                Cell::text(
                    assignment_modes
                        .iter()
                        .map(|mode| format!("{} {}", mode.id, field(Some(mode), "mode")))
                        .collect::<Vec<_>>()
                        .join("; "),
                ),
            ));
            for control in controls
                .get(&assignment.id)
                .map(Vec::as_slice)
                .unwrap_or(&[])
            {
                let detects = causes
                    .get(&control.id)
                    .map(|list| {
                        list.iter()
                            .map(|cause| format!("{} {}", cause.id, field(Some(cause), "cause")))
                            .collect::<Vec<_>>()
                            .join("; ")
                    })
                    .unwrap_or_else(|| "no PFMEA cause".to_owned());
                fields.push((
                    format!("Control {} detects", control.id),
                    Cell::text(detects),
                ));
                if let Some((gauge, asset)) = self.control_gauge(control) {
                    fields.push((
                        format!("Control {} gauge", control.id),
                        Cell::text(match asset {
                            Some(asset) => format!(
                                "{gauge} {} ({}, calibration due {})",
                                field(Some(&asset), "identity_label"),
                                field(Some(&asset), "status"),
                                asset
                                    .text("next_calibration_due")
                                    .unwrap_or_else(|| "not set".to_owned())
                            ),
                            None => format!("{gauge} (not readable)"),
                        }),
                    ));
                }
            }
            DetailPanel {
                title: format!("Selected assignment {}", assignment.id),
                fields,
            }
        });

        Ok(Page {
charts: Vec::new(),
            id: "processctrl".to_owned(),
            title: "Control Plan".to_owned(),
            description: "What is controlled at each step, how, how often, and the reaction when it is out of requirement.".to_owned(),
            actions: vec![
                PageAction {
                    label: "New control".to_owned(),
                    command: "add-control".to_owned(),
                },
                PageAction {
                    label: "Full plan".to_owned(),
                    command: "show-control-plan".to_owned(),
                },
            ],
            kpis: vec![
                kpi("Active assignments", assignments.len(), "characteristics on subjects", Tone::Blue),
                kpi("Controlled", controlled, "with at least one control", Tone::Green),
                kpi("Controls", control_count, "in the plan", Tone::Blue),
                kpi("Gaps", gaps.len(), "significant without control", Tone::Red),
            ],
            tables: vec![Table {
                title: "Control Plan".to_owned(),
                columns: [
                    "ID", "Step", "Characteristic", "Class", "Requirement", "Control", "Method",
                    "Technique", "Sample", "Frequency", "Reaction", "Gauge",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings: [
                (
                    "legal, safety, special or critical characteristics without a control",
                    gaps,
                ),
                (
                    "control(s) use a gauge that is not in service",
                    gauge_findings,
                ),
            ]
            .into_iter()
            .filter(|(_, items)| !items.is_empty())
            .map(|(title, items)| Finding {
                title: title.to_owned(),
                items,
            })
            .collect(),
        })
    }

    /// 8D problem solving: every report with its progress, and the selected report's steps,
    /// analysis and what still stands between it and its closure.
    pub fn page_eight_d(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let reports = rows(&self.query_quality(EIGHT_D_TYPE, None, None)?);
        let mut table_rows = Vec::new();
        let (mut open, mut ready, mut closed) = (0, 0, 0);
        let mut gaps_by_report = BTreeMap::new();
        for report in &reports {
            let status = field(Some(report), "status");
            let written = STEPS
                .iter()
                .filter(|step| report.text(&step_property(step)).is_some())
                .count();
            let gaps = if status == "closed" {
                closed += 1;
                Vec::new()
            } else {
                open += 1;
                let gaps = self.closure_gaps(report)?;
                if gaps.is_empty() {
                    ready += 1;
                }
                gaps
            };
            table_rows.push(TableRow {
                id: report.id.clone(),
                cells: vec![
                    Cell::Link(report.id.clone()),
                    Cell::text(field(Some(report), "title")),
                    Cell::pill(status.clone()),
                    Cell::Link(field(Some(report), "failure_mode")),
                    Cell::Link(field(Some(report), "root_cause")),
                    Cell::text(field(Some(report), "owner")),
                    Cell::text(format!("{written}/{}", STEPS.len())),
                    Cell::text(if status == "closed" {
                        "-".to_owned()
                    } else {
                        gaps.len().to_string()
                    }),
                ],
            });
            gaps_by_report.insert(report.id.clone(), gaps);
        }

        let selected = match select {
            Some(id) => Some(
                reports
                    .iter()
                    .find(|report| report.id == id)
                    .ok_or_else(|| format!("{id} is not an 8D report"))?,
            ),
            None => reports.first(),
        };
        let mut findings = Vec::new();
        let detail = match selected {
            None => None,
            Some(report) => {
                let mut fields = vec![
                    ("Title".to_owned(), Cell::text(field(Some(report), "title"))),
                    (
                        "Status".to_owned(),
                        Cell::pill(field(Some(report), "status")),
                    ),
                    ("Team".to_owned(), Cell::text(field(Some(report), "team"))),
                ];
                for (step, title) in STEPS.iter().zip(STEP_TITLES) {
                    fields.push((
                        format!("{step} {title}"),
                        Cell::text(
                            report
                                .text(&step_property(step))
                                .unwrap_or_else(|| "-".to_owned()),
                        ),
                    ));
                }
                let mut entries = rows(&self.query_quality(
                    ANALYSIS_ENTRY_TYPE,
                    None,
                    Some(equals("eight_d", reference_value(&report.id))),
                )?);
                entries.sort_by_key(|entry| {
                    (
                        field(Some(entry), "kind") != "why",
                        field(Some(entry), "kind"),
                        entry.number("order").unwrap_or(0.0) as u64,
                    )
                });
                for entry in &entries {
                    let kind = field(Some(entry), "kind");
                    let label = if kind == "why" {
                        format!("Why {}", field(Some(entry), "order"))
                    } else {
                        format!("6M {kind}")
                    };
                    fields.push((label, Cell::text(field(Some(entry), "text"))));
                }
                let gaps = gaps_by_report.remove(&report.id).unwrap_or_default();
                if !gaps.is_empty() {
                    findings.push(Finding {
                        title: format!("item(s) before {} can be closed", report.id),
                        items: gaps,
                    });
                }
                Some(DetailPanel {
                    title: format!("Selected 8D {}", report.id),
                    fields,
                })
            }
        };

        Ok(Page {
charts: Vec::new(),
            id: "eightd".to_owned(),
            title: "8D Problem Solving".to_owned(),
            description: "Problems from PFMEA failure modes, worked through D0 to D8 with 5-Why and 6M analysis, closed only when the PFMEA is updated.".to_owned(),
            actions: vec![
                PageAction {
                    label: "New 8D".to_owned(),
                    command: "open-8d".to_owned(),
                },
                PageAction {
                    label: "Write step".to_owned(),
                    command: "set-8d-step".to_owned(),
                },
                PageAction {
                    label: "Add analysis".to_owned(),
                    command: "add-8d-analysis".to_owned(),
                },
                PageAction {
                    label: "Close".to_owned(),
                    command: "close-8d".to_owned(),
                },
            ],
            kpis: vec![
                kpi("8D reports", reports.len(), "all", Tone::Blue),
                kpi("Open", open, "open or in progress", Tone::Orange),
                kpi("Ready to close", ready, "nothing missing", Tone::Green),
                kpi("Closed", closed, "done", Tone::Green),
            ],
            tables: vec![Table {
                title: "8D reports".to_owned(),
                columns: [
                    "ID", "Title", "Status", "Failure mode", "Root cause", "Owner", "Steps",
                    "To close",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings,
        })
    }
}

/// One rated PFMEA line, as the risk pages need it.
struct RiskLine {
    cause: Row,
    mode: Option<Row>,
    severity: u8,
    occurrence: u8,
    detection: u8,
}

impl RiskLine {
    fn rpn(&self) -> u32 {
        rpn(self.severity, self.occurrence, self.detection)
    }

    fn priority(&self) -> String {
        action_priority(self.severity, self.occurrence, self.detection)
            .map(String::from)
            .unwrap_or_else(|| "?".to_owned())
    }

    fn row(&self) -> TableRow {
        let score = self.rpn();
        let priority = self.priority();
        TableRow {
            id: self.cause.id.clone(),
            cells: vec![
                Cell::Link(self.cause.id.clone()),
                Cell::text(field(self.mode.as_ref(), "mode")),
                Cell::text(field(Some(&self.cause), "cause")),
                Cell::text(self.severity.to_string()),
                Cell::text(self.occurrence.to_string()),
                Cell::text(self.detection.to_string()),
                Cell::text(score.to_string()),
                Cell::pill(rpn_level(score)),
                Cell::Pill(priority.clone(), Tone::for_priority(&priority)),
                Cell::pill(field(Some(&self.cause), "status")),
            ],
        }
    }
}

const RISK_COLUMNS: [&str; 10] = [
    "ID",
    "Failure mode",
    "Cause",
    "S",
    "O",
    "D",
    "RPN",
    "Level",
    "AP",
    "Status",
];

impl DemoApp {
    fn risk_lines(&self) -> Result<Vec<RiskLine>, String> {
        let modes = by_id(rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?));
        Ok(rows(&self.query_quality(FAILURE_CAUSE_TYPE, None, None)?)
            .into_iter()
            .map(|cause| {
                let mode = modes.get(&field(Some(&cause), "failure_mode")).cloned();
                RiskLine {
                    severity: mode
                        .as_ref()
                        .map(|mode| rating(mode, "severity"))
                        .unwrap_or(0),
                    occurrence: rating(&cause, "occurrence"),
                    detection: rating(&cause, "detection"),
                    mode,
                    cause,
                }
            })
            .collect())
    }

    /// The Open FMEA HTML risk matrix: severity rows 10 to 1, occurrence columns 1 to 10,
    /// the number of PFMEA lines in each cell. `select` is a cell, written `S-O`, or a row of
    /// the matrix (`S8`), which is what picking that row asks for.
    pub fn page_risk_matrix(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let lines = self.risk_lines()?;
        // Row `S8` of the matrix: every line of that severity.
        let row = select
            .and_then(|text| text.strip_prefix('S'))
            .and_then(|text| text.parse::<u8>().ok())
            .filter(|severity| (1..=10).contains(severity));
        // A line of the list below is shown in its cell.
        let picked = select.and_then(|id| lines.iter().find(|line| line.cause.id == id));
        let cell = match select {
            None => None,
            Some(_) if row.is_some() => None,
            Some(_) if picked.is_some() => picked.map(|line| (line.severity, line.occurrence)),
            Some(text) => {
                let parsed = text.split_once('-').and_then(|(s, o)| {
                    let s = s.parse::<u8>().ok().filter(|s| (1..=10).contains(s))?;
                    let o = o.parse::<u8>().ok().filter(|o| (1..=10).contains(o))?;
                    Some((s, o))
                });
                Some(parsed.ok_or_else(|| {
                    format!("{text} is not a matrix cell; write severity-occurrence, e.g. 8-6")
                })?)
            }
        };

        let mut columns = vec!["S \\ O".to_owned()];
        columns.extend((1..=10).map(|occurrence| occurrence.to_string()));
        let matrix_rows = (1..=10u8)
            .rev()
            .map(|severity| {
                let mut cells = vec![Cell::text(severity.to_string())];
                cells.extend((1..=10u8).map(|occurrence| {
                    let count = lines
                        .iter()
                        .filter(|line| line.severity == severity && line.occurrence == occurrence)
                        .count();
                    let worst = lines
                        .iter()
                        .filter(|line| line.severity == severity && line.occurrence == occurrence)
                        .map(RiskLine::rpn)
                        .max()
                        .unwrap_or(0);
                    match count {
                        0 => Cell::text("."),
                        count => Cell::Pill(count.to_string(), Tone::for_text(rpn_level(worst))),
                    }
                }));
                TableRow {
                    id: format!("S{severity}"),
                    cells,
                }
            })
            .collect();

        let mut ranked = lines.iter().collect::<Vec<_>>();
        ranked.sort_by(|left, right| {
            right
                .rpn()
                .cmp(&left.rpn())
                .then_with(|| crate::ids::in_order(&left.cause.id, &right.cause.id))
        });
        let level_count = |level: &str| {
            lines
                .iter()
                .filter(|line| rpn_level(line.rpn()) == level)
                .count()
        };
        let mut tables = vec![
            Table {
                title: "Risk matrix (lines per severity and occurrence; colour = highest RPN level in the cell)".to_owned(),
                columns,
                rows: matrix_rows,
            },
            Table {
                title: "All lines by RPN".to_owned(),
                columns: RISK_COLUMNS.map(str::to_owned).to_vec(),
                rows: ranked.iter().map(|line| line.row()).collect(),
            },
        ];
        if let Some(severity) = row {
            tables.push(Table {
                title: format!("Selected severity S{severity}"),
                columns: RISK_COLUMNS.map(str::to_owned).to_vec(),
                rows: ranked
                    .iter()
                    .filter(|line| line.severity == severity)
                    .map(|line| line.row())
                    .collect(),
            });
        }
        if let Some((severity, occurrence)) = cell {
            tables.push(Table {
                title: format!("Selected cell S{severity} O{occurrence}"),
                columns: RISK_COLUMNS.map(str::to_owned).to_vec(),
                rows: ranked
                    .iter()
                    .filter(|line| line.severity == severity && line.occurrence == occurrence)
                    .map(|line| line.row())
                    .collect(),
            });
        }

        Ok(Page {
charts: Vec::new(),
            id: "riskmatrix".to_owned(),
            title: "Risk Matrix".to_owned(),
            description: "PFMEA risk by severity (S) and occurrence (O); RPN = S x O x D, Action Priority per AIAG-VDA.".to_owned(),
            actions: vec![
                PageAction {
                    label: "Select cell".to_owned(),
                    command: "page riskmatrix --select=<S>-<O>".to_owned(),
                },
                PageAction {
                    label: "PFMEA".to_owned(),
                    command: "page pfmea".to_owned(),
                },
            ],
            kpis: vec![
                kpi("Lines", lines.len(), "rated", Tone::Blue),
                kpi("Very High", level_count("Very High"), "RPN 200 and above", Tone::Red),
                kpi("High", level_count("High"), "RPN 100 to 199", Tone::Red),
                kpi(
                    "AP H",
                    lines.iter().filter(|line| line.priority() == "H").count(),
                    "action priority high",
                    Tone::Red,
                ),
            ],
            tables,
            detail: None,
            findings: Vec::new(),
        })
    }

    /// Every action with its PFMEA line and that line's current priority, as in the Open
    /// FMEA HTML Actions page.
    pub fn page_actions(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let actions = rows(&self.query_quality(ACTION_TYPE, None, None)?);
        let lines = self
            .risk_lines()?
            .into_iter()
            .map(|line| (line.cause.id.clone(), line))
            .collect::<BTreeMap<_, _>>();
        let status_count = |statuses: &[&str]| {
            actions
                .iter()
                .filter(|action| statuses.contains(&field(Some(action), "status").as_str()))
                .count()
        };
        let mut still_high = Vec::new();
        let table_rows = actions
            .iter()
            .map(|action| {
                let line = lines.get(&field(Some(action), "cause"));
                let priority = line
                    .map(RiskLine::priority)
                    .unwrap_or_else(|| "?".to_owned());
                let status = field(Some(action), "status");
                if priority == "H" && matches!(status.as_str(), "completed" | "closed") {
                    still_high.push(format!(
                        "{} {} on {}",
                        action.id,
                        field(Some(action), "title"),
                        field(Some(action), "cause")
                    ));
                }
                TableRow {
                    id: action.id.clone(),
                    cells: vec![
                        Cell::Link(action.id.clone()),
                        Cell::text(field(Some(action), "title")),
                        Cell::Link(field(Some(action), "cause")),
                        Cell::text(field(line.map(|line| &line.cause), "cause")),
                        Cell::text(field(Some(action), "action_type")),
                        Cell::text(field(Some(action), "responsible")),
                        Cell::text(field(Some(action), "due")),
                        Cell::pill(status),
                        Cell::Pill(priority.clone(), Tone::for_priority(&priority)),
                    ],
                }
            })
            .collect();

        let selected = match select {
            Some(id) => Some(
                actions
                    .iter()
                    .find(|action| action.id == id)
                    .ok_or_else(|| format!("{id} is not an action"))?,
            ),
            None => actions.first(),
        };
        let detail = selected.map(|action| {
            let line = lines.get(&field(Some(action), "cause"));
            DetailPanel {
                title: format!("Selected action {}", action.id),
                fields: vec![
                    ("Title".to_owned(), Cell::text(field(Some(action), "title"))),
                    (
                        "Type".to_owned(),
                        Cell::text(field(Some(action), "action_type")),
                    ),
                    (
                        "Responsible".to_owned(),
                        Cell::text(field(Some(action), "responsible")),
                    ),
                    ("Due".to_owned(), Cell::text(field(Some(action), "due"))),
                    (
                        "Status".to_owned(),
                        Cell::pill(field(Some(action), "status")),
                    ),
                    (
                        "PFMEA line".to_owned(),
                        Cell::text(match line {
                            Some(line) => format!(
                                "{} {} (S{} O{} D{}, RPN {}, AP {})",
                                line.cause.id,
                                field(Some(&line.cause), "cause"),
                                line.severity,
                                line.occurrence,
                                line.detection,
                                line.rpn(),
                                line.priority()
                            ),
                            None => field(Some(action), "cause"),
                        }),
                    ),
                ],
            }
        });

        Ok(Page {
            charts: Vec::new(),
            id: "actions".to_owned(),
            title: "Actions".to_owned(),
            description: "Action plans on PFMEA lines and their effect on the line's priority."
                .to_owned(),
            actions: vec![
                PageAction {
                    label: "New action".to_owned(),
                    command: "add-action".to_owned(),
                },
                PageAction {
                    label: "Change status".to_owned(),
                    command: "set-action-status".to_owned(),
                },
                PageAction {
                    label: "Re-rate line".to_owned(),
                    command: "rate-failure-cause".to_owned(),
                },
            ],
            kpis: vec![
                kpi("Actions", actions.len(), "all", Tone::Blue),
                kpi("Open", status_count(&["open"]), "not started", Tone::Blue),
                kpi(
                    "In progress",
                    status_count(&["in_progress"]),
                    "being done",
                    Tone::Orange,
                ),
                kpi(
                    "Done",
                    status_count(&["completed", "closed"]),
                    "completed or closed",
                    Tone::Green,
                ),
                kpi(
                    "Cancelled",
                    status_count(&["cancelled"]),
                    "dropped",
                    Tone::Blue,
                ),
            ],
            tables: vec![Table {
                title: "Actions".to_owned(),
                columns: [
                    "ID",
                    "Title",
                    "Line",
                    "Cause",
                    "Type",
                    "Responsible",
                    "Due",
                    "Status",
                    "Line AP",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings: if still_high.is_empty() {
                Vec::new()
            } else {
                vec![Finding {
                    title: "actions done while their line is still AP H (re-rate the line)"
                        .to_owned(),
                    items: still_high,
                }]
            },
        })
    }
}

impl DemoApp {
    /// The Open FMEA HTML System Characteristics page: every characteristic with where it is
    /// used, whether it is controlled and analysed, and the dependencies it takes part in.
    pub fn page_system_characteristics(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let characteristics = rows(&self.query_quality(CHARACTERISTIC_TYPE, None, None)?);
        let active = Predicate::Not(Box::new(Predicate::Exists {
            field: "ended_at".to_owned(),
        }));
        let assignments = rows(&self.query_quality(ASSIGNMENT_TYPE, None, Some(active))?);
        let by_characteristic = grouped(assignments.clone(), "characteristic");
        let assignment_by_id = by_id(assignments);
        let names = characteristics
            .iter()
            .map(|row| (row.id.clone(), field(Some(row), "name")))
            .collect::<BTreeMap<_, _>>();
        let subjects = by_id(rows(&self.query_quality(SUBJECT_TYPE, None, None)?));
        let controls = grouped(
            rows(&self.query_quality(CONTROL_TYPE, None, None)?),
            "assignment",
        );
        let modes = grouped(
            rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?),
            "assignment",
        );
        let dependencies = rows(&self.query_quality(DEPENDENCY_TYPE, None, None)?);

        // "Water temperature @ Quench step" for an assignment.
        let place = |assignment_id: &str| match assignment_by_id.get(assignment_id) {
            Some(assignment) => format!(
                "{} @ {}",
                names
                    .get(&field(Some(assignment), "characteristic"))
                    .cloned()
                    .unwrap_or_default(),
                field(subjects.get(&field(Some(assignment), "subject")), "name")
            ),
            None => assignment_id.to_owned(),
        };
        let significant =
            |row: &Row| NEEDS_CONTROL.contains(&field(Some(row), "significance").as_str());

        let mut unused = Vec::new();
        let mut not_analysed = Vec::new();
        let mut table_rows = Vec::new();
        for characteristic in &characteristics {
            let used = by_characteristic
                .get(&characteristic.id)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let controlled = used
                .iter()
                .filter(|assignment| controls.contains_key(&assignment.id))
                .count();
            let mode_count = used
                .iter()
                .map(|assignment| modes.get(&assignment.id).map_or(0, Vec::len))
                .sum::<usize>();
            let links = dependencies
                .iter()
                .filter(|dependency| {
                    ["from", "to"].iter().any(|end| {
                        used.iter()
                            .any(|assignment| field(Some(dependency), end) == assignment.id)
                    })
                })
                .count();
            let class = field(Some(characteristic), "significance");
            if significant(characteristic) {
                if used.is_empty() {
                    unused.push(format!(
                        "{} {} [{class}]",
                        characteristic.id,
                        field(Some(characteristic), "name")
                    ));
                }
                for assignment in used {
                    if !modes.contains_key(&assignment.id) {
                        // Written as show-fmea writes it, so both lists read the same.
                        not_analysed.push(format!(
                            "{} {} [{class}] @ {}",
                            assignment.id,
                            field(Some(characteristic), "name"),
                            field(subjects.get(&field(Some(assignment), "subject")), "name")
                        ));
                    }
                }
            }
            table_rows.push(TableRow {
                id: characteristic.id.clone(),
                cells: vec![
                    Cell::Link(characteristic.id.clone()),
                    Cell::text(field(Some(characteristic), "name")),
                    Cell::text(field(Some(characteristic), "kind")),
                    Cell::text(field(Some(characteristic), "domain")),
                    if class.is_empty() || class == "none" {
                        Cell::text("")
                    } else {
                        Cell::pill(class.clone())
                    },
                    Cell::text(field(Some(characteristic), "value_space")),
                    Cell::text(field(Some(characteristic), "unit")),
                    Cell::text(used.len().to_string()),
                    if used.is_empty() {
                        Cell::text("")
                    } else {
                        Cell::text(format!("{controlled}/{}", used.len()))
                    },
                    Cell::text(mode_count.to_string()),
                    Cell::text(links.to_string()),
                ],
            });
        }

        let selected = match select {
            Some(id) => Some(
                characteristics
                    .iter()
                    .find(|row| row.id == id)
                    .ok_or_else(|| format!("{id} is not a characteristic"))?,
            ),
            None => characteristics.first(),
        };
        let detail =
            selected.map(|characteristic| {
                let mut fields = [
                    ("Kind", "kind"),
                    ("Domain", "domain"),
                    ("Class", "significance"),
                    ("Value space", "value_space"),
                    ("Unit", "unit"),
                ]
                .iter()
                .map(|(label, name)| {
                    (
                        (*label).to_owned(),
                        Cell::text(field(Some(characteristic), name)),
                    )
                })
                .collect::<Vec<_>>();
                let used = by_characteristic
                    .get(&characteristic.id)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                if used.is_empty() {
                    fields.push(("Used on".to_owned(), Cell::text("no subject")));
                }
                let list = |rows: Option<&Vec<Row>>, name: &str| {
                    rows.map(|rows| {
                        rows.iter()
                            .map(|row| format!("{} {}", row.id, field(Some(row), name)))
                            .collect::<Vec<_>>()
                            .join("; ")
                    })
                    .unwrap_or_else(|| "none".to_owned())
                };
                for assignment in used {
                    fields.push((
                        format!("Assignment {}", assignment.id),
                        Cell::text(format!(
                        "{} ({}, requirement {}, last value {}); controls: {}; failure modes: {}",
                        field(subjects.get(&field(Some(assignment), "subject")), "name"),
                        field(Some(assignment), "role"),
                        assignment
                            .text("requirement")
                            .unwrap_or_else(|| "none".to_owned()),
                        assignment.text("value").unwrap_or_else(|| "none".to_owned()),
                        list(controls.get(&assignment.id), "technique"),
                        list(modes.get(&assignment.id), "mode"),
                    )),
                    ));
                }
                for dependency in &dependencies {
                    let from = field(Some(dependency), "from");
                    let to = field(Some(dependency), "to");
                    if used
                        .iter()
                        .any(|assignment| assignment.id == from || assignment.id == to)
                    {
                        fields.push((
                            format!("Dependency {}", dependency.id),
                            Cell::text(format!(
                                "{} --{}/{}--> {}",
                                place(&from),
                                field(Some(dependency), "kind"),
                                field(Some(dependency), "evidence_status"),
                                place(&to)
                            )),
                        ));
                    }
                }
                DetailPanel {
                    title: format!(
                        "Selected characteristic {} {}",
                        characteristic.id,
                        field(Some(characteristic), "name")
                    ),
                    fields,
                }
            });

        Ok(Page {
charts: Vec::new(),
            id: "systemchars".to_owned(),
            title: "System Characteristics".to_owned(),
            description: "Every characteristic: where it is used, whether it is controlled and analysed, and how it depends on others.".to_owned(),
            actions: vec![
                PageAction {
                    label: "New characteristic".to_owned(),
                    command: "define-characteristic".to_owned(),
                },
                PageAction {
                    label: "Assign to subject".to_owned(),
                    command: "assign-characteristic".to_owned(),
                },
                PageAction {
                    label: "New dependency".to_owned(),
                    command: "add-dependency".to_owned(),
                },
                PageAction {
                    label: "Diagram".to_owned(),
                    command: "show-characteristics".to_owned(),
                },
            ],
            kpis: vec![
                kpi("Characteristics", characteristics.len(), "defined", Tone::Blue),
                kpi(
                    "Significant",
                    characteristics.iter().filter(|row| significant(row)).count(),
                    "legal, safety, special or critical",
                    Tone::Orange,
                ),
                kpi(
                    "In use",
                    characteristics
                        .iter()
                        .filter(|row| by_characteristic.contains_key(&row.id))
                        .count(),
                    "on at least one subject",
                    Tone::Green,
                ),
                kpi("Dependencies", dependencies.len(), "between assignments", Tone::Blue),
                kpi("Not analysed", not_analysed.len(), "significant, no PFMEA", Tone::Red),
            ],
            tables: vec![Table {
                title: "Characteristics".to_owned(),
                columns: [
                    "ID", "Name", "Kind", "Domain", "Class", "Value space", "Unit", "Used on",
                    "Controlled", "Failure modes", "Dependencies",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings: [
                (
                    "legal, safety, special or critical characteristics not used on any subject",
                    unused,
                ),
                (
                    "legal, safety, special or critical characteristics not analysed",
                    not_analysed,
                ),
            ]
            .into_iter()
            .filter(|(_, items)| !items.is_empty())
            .map(|(title, items)| Finding {
                title: title.to_owned(),
                items,
            })
            .collect(),
        })
    }
}
