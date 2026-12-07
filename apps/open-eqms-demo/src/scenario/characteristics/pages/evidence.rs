//! VALIDATION & CHANGE pages after the owner's Open FMEA HTML application: Evidence & Tests
//! and Validation Trajectory, built on the `evidence_model` content.

use super::elements::priority_cell;
use super::*;
use crate::evidence_model::{EVIDENCE_TYPE, VALIDATION_TYPE};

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
            .then_with(|| left.id.cmp(&right.id))
    });
    rows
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

        let selected = match select {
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

        Ok(Page {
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
        })
    }
}
