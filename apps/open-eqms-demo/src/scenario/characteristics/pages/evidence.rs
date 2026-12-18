//! VALIDATION & CHANGE pages after the owner's Open FMEA HTML application: Evidence & Tests
//! and Validation Trajectory, built on the `evidence_model` content.

use super::elements::priority_cell;
use super::*;
use crate::evidence_model::{EVIDENCE_TYPE, VALIDATION_TYPE};
use crate::fmea_model::{FAILURE_CAUSE_TYPE, FAILURE_MODE_TYPE};
use crate::validation_model::{
    state_name, status_of, STAGES, STAGE_STATES, TEST_KINDS, VALIDATION_TEST_TYPE,
};
use crate::view_model::{Chart, ChartSeries};

fn result_cell(result: &str) -> Cell {
    let tone = match result {
        "pass" | "effective" => Tone::Green,
        "fail" | "not_effective" => Tone::Red,
        "inconclusive" => Tone::Orange,
        _ => Tone::Blue,
    };
    Cell::Pill(result.replace('_', " "), tone)
}

/// Rows in date order, then identity order (dates are YYYY-MM-DD).
fn by_date(mut rows: Vec<Row>) -> Vec<Row> {
    rows.sort_by(|left, right| {
        field(Some(left), "date")
            .cmp(&field(Some(right), "date"))
            .then_with(|| crate::ids::in_order(&left.id, &right.id))
    });
    rows
}

fn table_of(title: &str, columns: &[&str], rows: Vec<TableRow>) -> Table {
    Table {
        title: title.to_owned(),
        columns: columns.iter().map(|&column| column.to_owned()).collect(),
        rows,
    }
}

fn is_done(action: &Row) -> bool {
    matches!(
        field(Some(action), "status").as_str(),
        "completed" | "closed"
    )
}

impl DemoApp {
    /// Every piece of evidence with what it proves, as in the Open FMEA HTML Evidence &
    /// Tests page. `select` is a piece of evidence.
    pub fn page_evidence(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let evidence = by_date(rows(&self.query_quality(EVIDENCE_TYPE, None, None)?));
        let actions = by_id(rows(&self.query_quality(ACTION_TYPE, None, None)?));
        let controls = by_id(rows(&self.query_quality(CONTROL_TYPE, None, None)?));
        let validations = grouped(
            rows(&self.query_quality(VALIDATION_TYPE, None, None)?),
            "evidence",
        );
        let places = self.places()?;
        let target = |row: &Row| match (row.text("action"), row.text("control")) {
            (Some(action), _) => (action.clone(), field(actions.get(&action), "title")),
            (None, Some(control)) => (
                control.clone(),
                format!(
                    "{} on {}",
                    field(controls.get(&control), "technique"),
                    places.of(&field(controls.get(&control), "assignment"))
                ),
            ),
            (None, None) => (String::new(), String::new()),
        };
        let count = |result: &str| {
            evidence
                .iter()
                .filter(|row| field(Some(row), "result") == result)
                .count()
        };

        let without = actions
            .values()
            .filter(|action| is_done(action))
            .filter(|action| {
                !evidence
                    .iter()
                    .any(|row| row.text("action").as_deref() == Some(action.id.as_str()))
            })
            .map(|action| {
                format!(
                    "{} {} on {}",
                    action.id,
                    field(Some(action), "title"),
                    field(Some(action), "cause")
                )
            })
            .collect::<Vec<_>>();
        // The latest evidence of each control decides; by_date keeps the last one.
        let mut latest_for_control = BTreeMap::new();
        for row in &evidence {
            if let Some(control) = row.text("control") {
                latest_for_control.insert(control, row);
            }
        }
        let failing_controls = latest_for_control
            .iter()
            .filter(|(_, row)| field(Some(row), "result") == "fail")
            .map(|(control, row)| {
                format!(
                    "{control} {}: {} {} ({})",
                    target(row).1,
                    row.id,
                    field(Some(row), "title"),
                    field(Some(row), "date")
                )
            })
            .collect::<Vec<_>>();

        let table_rows = evidence
            .iter()
            .map(|row| {
                let (id, what) = target(row);
                TableRow {
                    id: row.id.clone(),
                    cells: vec![
                        Cell::Link(row.id.clone()),
                        Cell::text(field(Some(row), "title")),
                        Cell::text(field(Some(row), "kind").replace('_', " ")),
                        Cell::Link(id),
                        Cell::text(what),
                        result_cell(&field(Some(row), "result")),
                        Cell::text(field(Some(row), "date")),
                        Cell::text(field(Some(row), "reference")),
                    ],
                }
            })
            .collect();

        let selected = match select {
            Some(id) => Some(
                evidence
                    .iter()
                    .find(|row| row.id == id)
                    .ok_or_else(|| format!("{id} is not evidence"))?,
            ),
            None => evidence.first(),
        };
        let detail = selected.map(|row| {
            let (id, what) = target(row);
            let mut fields = vec![
                ("Title".to_owned(), Cell::text(field(Some(row), "title"))),
                (
                    "Kind".to_owned(),
                    Cell::text(field(Some(row), "kind").replace('_', " ")),
                ),
                (
                    if row.text("action").is_some() {
                        "For action".to_owned()
                    } else {
                        "For control".to_owned()
                    },
                    Cell::text(format!("{id} {what}")),
                ),
                (
                    "Result".to_owned(),
                    result_cell(&field(Some(row), "result")),
                ),
                ("Date".to_owned(), Cell::text(field(Some(row), "date"))),
                (
                    "Reference".to_owned(),
                    Cell::text(field(Some(row), "reference")),
                ),
            ];
            for validation in validations.get(&row.id).map(Vec::as_slice).unwrap_or(&[]) {
                fields.push((
                    format!("Validation {}", validation.id),
                    Cell::text(format!(
                        "{} on {}",
                        field(Some(validation), "result").replace('_', " "),
                        field(Some(validation), "date")
                    )),
                ));
            }
            DetailPanel {
                title: format!("Selected evidence {}", row.id),
                fields,
            }
        });

        Ok(Page {
            charts: Vec::new(),
            id: "evidence".to_owned(),
            title: "Evidence & Tests".to_owned(),
            description: "Recorded proof for PFMEA actions and Control Plan controls.".to_owned(),
            actions: vec![
                PageAction {
                    label: "Add evidence".to_owned(),
                    command: "add-evidence".to_owned(),
                },
                PageAction {
                    label: "Validation".to_owned(),
                    command: "page validation".to_owned(),
                },
            ],
            kpis: vec![
                kpi("Evidence", evidence.len(), "all", Tone::Blue),
                kpi("Pass", count("pass"), "passed", Tone::Green),
                kpi("Fail", count("fail"), "failed", Tone::Red),
                kpi(
                    "Inconclusive",
                    count("inconclusive"),
                    "not decided",
                    Tone::Orange,
                ),
                kpi(
                    "Done without evidence",
                    without.len(),
                    "completed or closed actions",
                    Tone::Red,
                ),
            ],
            tables: vec![Table {
                title: "Evidence (by date)".to_owned(),
                columns: [
                    "ID",
                    "Title",
                    "Kind",
                    "For",
                    "What",
                    "Result",
                    "Date",
                    "Reference",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings: [
                ("completed or closed actions without evidence", without),
                ("controls whose latest evidence failed", failing_controls),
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

    /// Every action that is done or has been validated, with its validations in date order
    /// and what happened to its PFMEA line, as in the Open FMEA HTML Validation Trajectory
    /// page. `select` is an action.
    pub fn page_validation(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut tests = rows(&self.query_quality(VALIDATION_TEST_TYPE, None, None)?);
        tests.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let actions = rows(&self.query_quality(ACTION_TYPE, None, None)?);
        let evidence = grouped(
            by_date(rows(&self.query_quality(EVIDENCE_TYPE, None, None)?)),
            "action",
        );
        let validations = grouped(
            by_date(rows(&self.query_quality(VALIDATION_TYPE, None, None)?)),
            "action",
        );
        let lines = self
            .risk_lines()?
            .into_iter()
            .map(|line| (line.cause.id.clone(), line))
            .collect::<BTreeMap<_, _>>();
        let shown = actions
            .iter()
            .filter(|action| is_done(action) || validations.contains_key(&action.id))
            .collect::<Vec<_>>();
        let latest = |action: &Row| {
            validations
                .get(&action.id)
                .and_then(|list| list.last())
                .map(|validation| field(Some(validation), "result"))
        };

        let (mut effective, mut not_effective) = (0, 0);
        let (mut awaiting, mut effective_high, mut no_follow_up) =
            (Vec::new(), Vec::new(), Vec::new());
        let mut table_rows = Vec::new();
        for action in &shown {
            let cause = field(Some(action), "cause");
            let line = lines.get(&cause);
            let label = format!("{} {} on {cause}", action.id, field(Some(action), "title"));
            match latest(action).as_deref() {
                Some("effective") => {
                    effective += 1;
                    if line.is_some_and(|line| line.priority() == "H") {
                        effective_high.push(label.clone());
                    }
                }
                Some(_) => {
                    not_effective += 1;
                    let follow_up = actions.iter().any(|other| {
                        other.id != action.id
                            && field(Some(other), "cause") == cause
                            && matches!(
                                field(Some(other), "status").as_str(),
                                "open" | "in_progress"
                            )
                    });
                    if !follow_up {
                        no_follow_up.push(label.clone());
                    }
                }
                None => awaiting.push(label.clone()),
            }
            let action_evidence = evidence.get(&action.id).map(Vec::as_slice).unwrap_or(&[]);
            let result_count = |result: &str| {
                action_evidence
                    .iter()
                    .filter(|row| field(Some(row), "result") == result)
                    .count()
            };
            table_rows.push(TableRow {
                id: action.id.clone(),
                cells: vec![
                    Cell::Link(action.id.clone()),
                    Cell::text(field(Some(action), "title")),
                    Cell::Link(cause.clone()),
                    Cell::pill(field(Some(action), "status")),
                    Cell::text(format!(
                        "{} pass / {} fail",
                        result_count("pass"),
                        result_count("fail")
                    )),
                    Cell::text(
                        validations
                            .get(&action.id)
                            .map(|list| {
                                list.iter()
                                    .map(|validation| {
                                        format!(
                                            "{} {}",
                                            field(Some(validation), "date"),
                                            field(Some(validation), "result").replace('_', " ")
                                        )
                                    })
                                    .collect::<Vec<_>>()
                                    .join(" > ")
                            })
                            .unwrap_or_default(),
                    ),
                    match latest(action) {
                        Some(result) => result_cell(&result),
                        None => Cell::Pill("not validated".to_owned(), Tone::Orange),
                    },
                    Cell::text(match line {
                        Some(line) => match self.initial_rpn(line) {
                            Some(first) if first != line.rpn() => {
                                format!("{first} > {}", line.rpn())
                            }
                            _ => line.rpn().to_string(),
                        },
                        None => String::new(),
                    }),
                    priority_cell(line.map(RiskLine::priority).unwrap_or_default()),
                ],
            });
        }

        let selected = match select.filter(|id| !tests.iter().any(|test| test.id == *id)) {
            Some(id) => Some(
                shown
                    .iter()
                    .copied()
                    .find(|action| action.id == id)
                    .ok_or_else(|| format!("{id} is not a done or validated action"))?,
            ),
            None => shown.first().copied(),
        };
        let detail = selected.map(|action| {
            let cause = field(Some(action), "cause");
            let mut fields = vec![
                (
                    "Action".to_owned(),
                    Cell::text(field(Some(action), "title")),
                ),
                (
                    "Status".to_owned(),
                    Cell::pill(field(Some(action), "status")),
                ),
                (
                    "PFMEA line".to_owned(),
                    Cell::text(match lines.get(&cause) {
                        Some(line) => format!(
                            "{cause} {}: {}",
                            field(Some(&line.cause), "cause"),
                            self.rating_text(line)
                        ),
                        None => cause.clone(),
                    }),
                ),
            ];
            for row in evidence.get(&action.id).map(Vec::as_slice).unwrap_or(&[]) {
                fields.push((
                    format!("Evidence {}", row.id),
                    Cell::text(format!(
                        "{} ({}, {}, {})",
                        field(Some(row), "title"),
                        field(Some(row), "kind").replace('_', " "),
                        field(Some(row), "result"),
                        field(Some(row), "date")
                    )),
                ));
            }
            for validation in validations
                .get(&action.id)
                .map(Vec::as_slice)
                .unwrap_or(&[])
            {
                let note = validation
                    .text("note")
                    .map(|note| format!(": {note}"))
                    .unwrap_or_default();
                fields.push((
                    format!("Validation {}", validation.id),
                    Cell::text(format!(
                        "{} {} on evidence {}{note}",
                        field(Some(validation), "date"),
                        field(Some(validation), "result").replace('_', " "),
                        field(Some(validation), "evidence")
                    )),
                ));
            }
            DetailPanel {
                title: format!("Selected action {}", action.id),
                fields,
            }
        });

        let mut page = Page {
            charts: Vec::new(),
            id: "validation".to_owned(),
            title: "Validation Trajectory".to_owned(),
            description: "Whether each completed action worked, validation by validation, and what happened to its PFMEA line.".to_owned(),
            actions: vec![
                PageAction {
                    label: "Validate".to_owned(),
                    command: "validate-action".to_owned(),
                },
                PageAction {
                    label: "Add evidence".to_owned(),
                    command: "add-evidence".to_owned(),
                },
                PageAction {
                    label: "Re-rate line".to_owned(),
                    command: "rate-failure-cause".to_owned(),
                },
            ],
            kpis: vec![
                kpi("Actions", shown.len(), "done or validated", Tone::Blue),
                kpi("Effective", effective, "latest validation", Tone::Green),
                kpi("Not effective", not_effective, "latest validation", Tone::Red),
                kpi("Awaiting", awaiting.len(), "done, not validated", Tone::Orange),
                kpi(
                    "Effective, line AP H",
                    effective_high.len(),
                    "line not re-rated",
                    Tone::Red,
                ),
            ],
            tables: vec![Table {
                title: "Validation trajectory per action".to_owned(),
                columns: [
                    "ID",
                    "Action",
                    "Line",
                    "Status",
                    "Evidence",
                    "Validations",
                    "Current",
                    "Line RPN",
                    "AP",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings: [
                ("done actions awaiting validation", awaiting),
                (
                    "actions validated effective while their line is still AP H (re-rate the line)",
                    effective_high,
                ),
                (
                    "actions not effective with no open follow-up action on the same cause",
                    no_follow_up,
                ),
            ]
            .into_iter()
            .filter(|(_, items)| !items.is_empty())
            .map(|(title, items)| Finding {
                title: title.to_owned(),
                items,
            })
            .collect(),
        };
        self.add_trajectory(&mut page, &tests, select)?;
        Ok(page)
    }

    /// The trajectory of the validation tests through the stages, in front of the page of the
    /// effectiveness of the actions: what the Open FMEA HTML Validation Trajectory shows.
    fn add_trajectory(
        &mut self,
        page: &mut Page,
        tests: &[Row],
        select: Option<&str>,
    ) -> Result<(), String> {
        page.description = "Plan, execute and track validation tests through the stages of the product, and whether each completed action worked, validation by validation.".to_owned();
        page.actions.insert(
            0,
            PageAction {
                label: "Set stage".to_owned(),
                command: "set-validation-stage".to_owned(),
            },
        );
        page.actions.insert(
            0,
            PageAction {
                label: "New validation test".to_owned(),
                command: "add-validation-test".to_owned(),
            },
        );
        let states_of = |test: &Row| {
            STAGES
                .iter()
                .map(|(stage, _)| field(Some(test), stage))
                .collect::<Vec<_>>()
        };
        let modes = rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?);
        let causes = rows(&self.query_quality(FAILURE_CAUSE_TYPE, None, None)?);
        let ids_of = |test: &Row| {
            field(Some(test), "linked")
                .split(',')
                .map(|id| id.trim().to_owned())
                .filter(|id| !id.is_empty())
                .collect::<Vec<_>>()
        };
        // A failure mode is covered by a test that names it, or one of its causes.
        let covered = |mode: &Row, only_validated: bool| {
            tests.iter().any(|test| {
                let linked = ids_of(test);
                let proves = linked.contains(&mode.id)
                    || causes.iter().any(|cause| {
                        cause.text("failure_mode").as_deref() == Some(mode.id.as_str())
                            && linked.contains(&cause.id)
                    });
                proves && (!only_validated || field(Some(test), "validation") == "completed")
            })
        };
        let statuses = tests
            .iter()
            .map(|test| status_of(&states_of(test)))
            .collect::<Vec<_>>();
        let count = |status: &str| statuses.iter().filter(|known| **known == status).count();
        let linked_tests = tests.iter().filter(|test| !ids_of(test).is_empty()).count();

        let mut kpis = vec![
            kpi("Validations", tests.len(), "tests", Tone::Blue),
            kpi("Planned", count("Planned"), "not begun", Tone::Orange),
            kpi("In execution", count("In execution"), "begun", Tone::Blue),
            kpi("Completed", count("Completed"), "all done", Tone::Green),
            kpi("Overdue", count("Overdue"), "late", Tone::Red),
            kpi("Linked to FMEA", linked_tests, "name a line", Tone::Blue),
        ];
        kpis.append(&mut page.kpis);
        page.kpis = kpis;

        let stage_cell = |state: &str| match state {
            "completed" => Cell::Pill("done".to_owned(), Tone::Green),
            "in_execution" => Cell::Pill("running".to_owned(), Tone::Blue),
            "overdue" => Cell::Pill("overdue".to_owned(), Tone::Red),
            _ => Cell::text("-"),
        };
        let mut columns = vec!["ID", "Validation / Test", "Linked FMEA items"];
        columns.extend(STAGES.iter().map(|(_, name)| *name));
        columns.push("Status");
        let table_rows = tests
            .iter()
            .zip(&statuses)
            .map(|(test, status)| {
                let mut cells = vec![
                    Cell::Link(test.id.clone()),
                    Cell::text(field(Some(test), "name")),
                    Cell::text(field(Some(test), "linked")),
                ];
                cells.extend(states_of(test).iter().map(|state| stage_cell(state)));
                cells.push(Cell::Pill(
                    (*status).to_owned(),
                    match *status {
                        "Completed" => Tone::Green,
                        "Overdue" => Tone::Red,
                        "In execution" => Tone::Blue,
                        _ => Tone::Orange,
                    },
                ));
                TableRow {
                    id: test.id.clone(),
                    cells,
                }
            })
            .collect::<Vec<_>>();
        let mut front = vec![table_of(
            "Validation trajectory per test",
            &columns,
            table_rows,
        )];

        if !tests.is_empty() {
            let at_stage = |state: &str| {
                STAGES
                    .iter()
                    .map(|(stage, _)| {
                        tests
                            .iter()
                            .filter(|test| field(Some(test), stage) == state)
                            .count() as f64
                    })
                    .collect::<Vec<_>>()
            };
            page.charts.push(Chart {
                forecast: Vec::new(),
                graph: None,
                across: Vec::new(),
                title: "Tests at each stage".to_owned(),
                points: Vec::new(),
                lines: Vec::new(),
                flagged: Vec::new(),
                bars: STAGE_STATES
                    .iter()
                    .skip(1)
                    .map(|state| ChartSeries {
                        label: state_name(state).to_owned(),
                        values: at_stage(state),
                        tone: match *state {
                            "completed" => Tone::Green,
                            "overdue" => Tone::Red,
                            _ => Tone::Blue,
                        },
                    })
                    .collect(),
                labels: STAGES.iter().map(|(_, name)| (*name).to_owned()).collect(),
            });
            let by_kind = TEST_KINDS
                .iter()
                .filter_map(|kind| {
                    let of_kind = tests
                        .iter()
                        .filter(|test| field(Some(test), "kind") == *kind)
                        .count();
                    (of_kind > 0).then(|| TableRow {
                        id: (*kind).to_owned(),
                        cells: vec![Cell::text(*kind), Cell::text(of_kind.to_string())],
                    })
                })
                .collect::<Vec<_>>();
            front.push(table_of(
                "Validation type distribution",
                &["Kind", "Tests"],
                by_kind,
            ));
        }
        if !modes.is_empty() {
            let linked = modes.iter().filter(|mode| covered(mode, false)).count();
            let validated = modes.iter().filter(|mode| covered(mode, true)).count();
            let share = |count: usize| {
                format!(
                    "{count} of {} ({}%)",
                    modes.len(),
                    count * 100 / modes.len()
                )
            };
            front.push(table_of(
                "Validation coverage of the failure modes",
                &["Coverage", "Failure modes"],
                vec![
                    TableRow {
                        id: "linked".to_owned(),
                        cells: vec![
                            Cell::text("named by a validation test"),
                            Cell::text(share(linked)),
                        ],
                    },
                    TableRow {
                        id: "validated".to_owned(),
                        cells: vec![
                            Cell::text("named by a test whose Validation stage is completed"),
                            Cell::text(share(validated)),
                        ],
                    },
                ],
            ));
            let uncovered = modes
                .iter()
                .filter(|mode| {
                    !covered(mode, false) && mode.number("severity").unwrap_or(0.0) >= 9.0
                })
                .map(|mode| {
                    format!(
                        "{} {} (severity {})",
                        mode.id,
                        field(Some(mode), "mode"),
                        field(Some(mode), "severity")
                    )
                })
                .collect::<Vec<_>>();
            if !uncovered.is_empty() {
                page.findings.insert(
                    0,
                    Finding {
                        title:
                            "severe failure modes (severity 9 or 10) that no validation test names"
                                .to_owned(),
                        items: uncovered,
                    },
                );
            }
        }
        front.append(&mut page.tables);
        page.tables = front;
        let overdue = tests
            .iter()
            .zip(&statuses)
            .filter(|(_, status)| **status == "Overdue")
            .map(|(test, _)| format!("{} {}", test.id, field(Some(test), "name")))
            .collect::<Vec<_>>();
        if !overdue.is_empty() {
            page.findings.insert(
                0,
                Finding {
                    title: "validation tests with an overdue stage".to_owned(),
                    items: overdue,
                },
            );
        }

        // The detail: the picked test, or the first test while nothing is picked.
        let picked = match select {
            Some(id) => tests.iter().find(|test| test.id == id),
            None => tests.first(),
        };
        if let Some(test) = picked {
            let mut fields = vec![
                ("Test".to_owned(), Cell::text(field(Some(test), "name"))),
                ("Kind".to_owned(), Cell::text(field(Some(test), "kind"))),
                ("Status".to_owned(), Cell::pill(status_of(&states_of(test)))),
                (
                    "Proves".to_owned(),
                    Cell::text(match field(Some(test), "linked").as_str() {
                        "" => "no FMEA line named".to_owned(),
                        linked => linked.to_owned(),
                    }),
                ),
            ];
            for (key, label) in [("owner", "Owner"), ("due", "Due")] {
                if let Some(value) = test.text(key) {
                    fields.push((label.to_owned(), Cell::text(value)));
                }
            }
            for (stage, name) in STAGES {
                fields.push((
                    name.to_owned(),
                    Cell::text(state_name(&field(Some(test), stage))),
                ));
            }
            page.detail = Some(DetailPanel {
                title: format!("Validation test {}", test.id),
                fields,
            });
        }
        Ok(())
    }
}
