//! FMEA element catalogue pages after the owner's Open FMEA HTML application: Failure Modes,
//! Effects and Causes. They read the same PFMEA lines as the PFMEA and Risk Matrix pages, and
//! compare each line's current rating with its first one from the history library.

use super::*;
use crate::fmea_model::CAUSE_TYPES;

/// H before M before L before unknown.
fn priority_rank(priority: &str) -> u8 {
    match priority {
        "H" => 3,
        "M" => 2,
        "L" => 1,
        _ => 0,
    }
}

pub(super) fn highest_priority<'a>(lines: impl Iterator<Item = &'a RiskLine>) -> String {
    lines
        .map(RiskLine::priority)
        .max_by_key(|priority| priority_rank(priority))
        .unwrap_or_default()
}

pub(super) fn priority_cell(priority: String) -> Cell {
    if priority.is_empty() {
        return Cell::text("");
    }
    let tone = Tone::for_priority(&priority);
    Cell::Pill(priority, tone)
}

/// How a group of lines moved since they were first rated.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Trend {
    Improved,
    Worsened,
    Unchanged,
}

impl Trend {
    pub(super) fn of(initial: u32, current: u32) -> Self {
        match current.cmp(&initial) {
            std::cmp::Ordering::Less => Trend::Improved,
            std::cmp::Ordering::Greater => Trend::Worsened,
            std::cmp::Ordering::Equal => Trend::Unchanged,
        }
    }

    pub(super) fn cell(self) -> Cell {
        match self {
            Trend::Improved => Cell::Pill("improved".to_owned(), Tone::Green),
            Trend::Worsened => Cell::Pill("worsened".to_owned(), Tone::Red),
            Trend::Unchanged => Cell::text("unchanged"),
        }
    }
}

/// "Water temperature @ Quench step" for an assignment.
pub(super) struct Places {
    pub(super) assignments: BTreeMap<String, Row>,
    characteristics: BTreeMap<String, Row>,
    subjects: BTreeMap<String, Row>,
}

impl Places {
    pub(super) fn of(&self, assignment_id: &str) -> String {
        match self.assignments.get(assignment_id) {
            Some(assignment) => format!(
                "{} @ {}",
                field(
                    self.characteristics
                        .get(&field(Some(assignment), "characteristic")),
                    "name"
                ),
                field(
                    self.subjects.get(&field(Some(assignment), "subject")),
                    "name"
                )
            ),
            None => assignment_id.to_owned(),
        }
    }
}

impl DemoApp {
    pub(super) fn places(&self) -> Result<Places, String> {
        Ok(Places {
            assignments: by_id(rows(&self.query_quality(ASSIGNMENT_TYPE, None, None)?)),
            characteristics: by_id(rows(&self.query_quality(
                CHARACTERISTIC_TYPE,
                None,
                None,
            )?)),
            subjects: by_id(rows(&self.query_quality(SUBJECT_TYPE, None, None)?)),
        })
    }

    /// The RPN a line had when it was first rated, from the history library.
    pub(super) fn initial_rpn(&self, line: &RiskLine) -> Option<u32> {
        let mode = line.mode.as_ref()?;
        Some(rpn(
            self.first_rating(&mode.id, "severity")?,
            self.first_rating(&line.cause.id, "occurrence")?,
            self.first_rating(&line.cause.id, "detection")?,
        ))
    }

    /// Initial and current RPN summed over lines; `None` when there are no lines.
    fn trend(&self, lines: &[&RiskLine]) -> Option<Trend> {
        if lines.is_empty() {
            return None;
        }
        let current = lines.iter().map(|line| line.rpn()).sum();
        let initial = lines
            .iter()
            .map(|line| self.initial_rpn(line).unwrap_or_else(|| line.rpn()))
            .sum();
        Some(Trend::of(initial, current))
    }

    pub(super) fn rating_text(&self, line: &RiskLine) -> String {
        let mut text = format!(
            "S{} O{} D{}, RPN {} ({}), AP {}",
            line.severity,
            line.occurrence,
            line.detection,
            line.rpn(),
            rpn_level(line.rpn()),
            line.priority()
        );
        if let Some(initial) = self
            .initial_rpn(line)
            .filter(|initial| *initial != line.rpn())
        {
            let _ = write!(text, ", first RPN {initial}");
        }
        text
    }

    /// Every failure mode with the risk of its causes, its actions and its 8D reports, as in
    /// the Open FMEA HTML Failure Modes page.
    pub fn page_failure_modes(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let modes = rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?);
        let lines = self.risk_lines()?;
        let actions = grouped(rows(&self.query_quality(ACTION_TYPE, None, None)?), "cause");
        let reports = grouped(
            rows(&self.query_quality(EIGHT_D_TYPE, None, None)?),
            "failure_mode",
        );
        let places = self.places()?;
        let lines_of = |mode: &Row| {
            lines
                .iter()
                .filter(|line| line.mode.as_ref().map(|row| &row.id) == Some(&mode.id))
                .collect::<Vec<_>>()
        };
        let action_count = |mode_lines: &[&RiskLine]| {
            mode_lines
                .iter()
                .map(|line| actions.get(&line.cause.id).map_or(0, Vec::len))
                .sum::<usize>()
        };

        let (mut high_risk, mut with_actions, mut with_reports) = (0, 0, 0);
        let mut without_cause = Vec::new();
        let mut table_rows = Vec::new();
        for mode in &modes {
            let mode_lines = lines_of(mode);
            let worst = mode_lines.iter().map(|line| line.rpn()).max();
            let report_count = reports.get(&mode.id).map_or(0, Vec::len);
            let action_total = action_count(&mode_lines);
            if worst.is_some_and(|worst| worst >= 100) {
                high_risk += 1;
            }
            if action_total > 0 {
                with_actions += 1;
            }
            if report_count > 0 {
                with_reports += 1;
            }
            let status = if mode_lines.is_empty() {
                without_cause.push(format!(
                    "{} {} on {}",
                    mode.id,
                    field(Some(mode), "mode"),
                    places.of(&field(Some(mode), "assignment"))
                ));
                "no cause".to_owned()
            } else if mode_lines
                .iter()
                .all(|line| field(Some(&line.cause), "status") == "closed")
            {
                "closed".to_owned()
            } else {
                "open".to_owned()
            };
            table_rows.push(TableRow {
                id: mode.id.clone(),
                cells: vec![
                    Cell::Link(mode.id.clone()),
                    Cell::text(field(Some(mode), "mode")),
                    Cell::text(places.of(&field(Some(mode), "assignment"))),
                    Cell::text(field(Some(mode), "effect")),
                    Cell::text(rating(mode, "severity").to_string()),
                    Cell::text(mode_lines.len().to_string()),
                    match worst {
                        Some(worst) => Cell::text(worst.to_string()),
                        None => Cell::text(""),
                    },
                    match worst {
                        Some(worst) => Cell::pill(rpn_level(worst)),
                        None => Cell::text(""),
                    },
                    priority_cell(highest_priority(mode_lines.iter().copied())),
                    Cell::text(action_total.to_string()),
                    Cell::text(report_count.to_string()),
                    Cell::pill(status),
                ],
            });
        }

        let selected = match select {
            Some(id) => Some(
                modes
                    .iter()
                    .find(|mode| mode.id == id)
                    .ok_or_else(|| format!("{id} is not a failure mode"))?,
            ),
            None => modes.first(),
        };
        let detail = selected.map(|mode| {
            let mut fields = vec![
                (
                    "Failure mode".to_owned(),
                    Cell::text(field(Some(mode), "mode")),
                ),
                (
                    "Characteristic".to_owned(),
                    Cell::text(places.of(&field(Some(mode), "assignment"))),
                ),
                (
                    "Effect".to_owned(),
                    Cell::text(format!(
                        "{} ({} effect)",
                        field(Some(mode), "effect"),
                        field(Some(mode), "effect_level")
                    )),
                ),
                (
                    "Severity".to_owned(),
                    Cell::text(rating(mode, "severity").to_string()),
                ),
            ];
            for line in lines_of(mode) {
                let line_actions = actions
                    .get(&line.cause.id)
                    .map(|list| {
                        list.iter()
                            .map(|action| {
                                format!("{} ({})", action.id, field(Some(action), "status"))
                            })
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_else(|| "none".to_owned());
                fields.push((
                    format!("Cause {}", line.cause.id),
                    Cell::text(format!(
                        "{} [{}]: {}, {}; actions: {line_actions}",
                        field(Some(&line.cause), "cause"),
                        field(Some(&line.cause), "cause_type"),
                        self.rating_text(line),
                        field(Some(&line.cause), "status"),
                    )),
                ));
            }
            for report in reports.get(&mode.id).map(Vec::as_slice).unwrap_or(&[]) {
                fields.push((
                    format!("8D {}", report.id),
                    Cell::text(format!(
                        "{} ({})",
                        field(Some(report), "title"),
                        field(Some(report), "status")
                    )),
                ));
            }
            DetailPanel {
                title: format!("Selected failure mode {}", mode.id),
                fields,
            }
        });

        Ok(Page {
charts: Vec::new(),
            id: "failuremodes".to_owned(),
            title: "Failure Modes".to_owned(),
            description: "Every failure mode with the risk of its causes, the actions on them and the 8D reports opened on it.".to_owned(),
            actions: vec![
                PageAction {
                    label: "New failure mode".to_owned(),
                    command: "add-failure-mode".to_owned(),
                },
                PageAction {
                    label: "New cause".to_owned(),
                    command: "add-failure-cause".to_owned(),
                },
                PageAction {
                    label: "Open 8D".to_owned(),
                    command: "open-8d".to_owned(),
                },
            ],
            kpis: vec![
                kpi("Failure modes", modes.len(), "all", Tone::Blue),
                kpi("High risk", high_risk, "worst RPN 100 and above", Tone::Red),
                kpi("Linked to actions", with_actions, "at least one action", Tone::Green),
                kpi("Real cases", with_reports, "with an 8D report", Tone::Orange),
                kpi("Without cause", without_cause.len(), "not analysed further", Tone::Red),
            ],
            tables: vec![Table {
                title: "Failure modes".to_owned(),
                columns: [
                    "ID",
                    "Failure mode",
                    "Characteristic",
                    "Effect",
                    "S",
                    "Causes",
                    "Worst RPN",
                    "Level",
                    "AP",
                    "Actions",
                    "8D",
                    "Status",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings: if without_cause.is_empty() {
                Vec::new()
            } else {
                vec![Finding {
                    title: "failure modes without a cause".to_owned(),
                    items: without_cause,
                }]
            },
        })
    }

    /// Effects with their severity, the failure modes that lead to them and whether their
    /// risk went down since first rated, as in the Open FMEA HTML Effects page. An effect is
    /// identified by its text and level; `select` names one of its failure modes.
    pub fn page_effects(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let modes = rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?);
        let lines = self.risk_lines()?;
        let places = self.places()?;
        let mut effects = BTreeMap::<(String, String), Vec<&Row>>::new();
        for mode in &modes {
            effects
                .entry((
                    field(Some(mode), "effect"),
                    field(Some(mode), "effect_level"),
                ))
                .or_default()
                .push(mode);
        }
        let lines_of = |group: &[&Row]| {
            lines
                .iter()
                .filter(|line| {
                    line.mode
                        .as_ref()
                        .is_some_and(|row| group.iter().any(|mode| mode.id == row.id))
                })
                .collect::<Vec<_>>()
        };

        let (mut high, mut end, mut improved, mut worsened) = (0, 0, 0, 0);
        let mut inconsistent = Vec::new();
        let mut table_rows = Vec::new();
        for ((effect, level), group) in &effects {
            let severities = group
                .iter()
                .map(|mode| rating(mode, "severity"))
                .collect::<BTreeSet<_>>();
            if severities.len() > 1 {
                inconsistent.push(format!(
                    "{effect} ({level}): {}",
                    group
                        .iter()
                        .map(|mode| format!("{} S{}", mode.id, rating(mode, "severity")))
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            if severities.iter().any(|severity| *severity >= 7) {
                high += 1;
            }
            if level == "end" {
                end += 1;
            }
            let group_lines = lines_of(group);
            let trend = self.trend(&group_lines);
            match trend {
                Some(Trend::Improved) => improved += 1,
                Some(Trend::Worsened) => worsened += 1,
                _ => {}
            }
            table_rows.push(TableRow {
                id: group[0].id.clone(),
                cells: vec![
                    Cell::text(effect.clone()),
                    Cell::text(level.clone()),
                    Cell::text(
                        severities
                            .iter()
                            .map(u8::to_string)
                            .collect::<Vec<_>>()
                            .join(", "),
                    ),
                    Cell::text(
                        group
                            .iter()
                            .map(|mode| mode.id.clone())
                            .collect::<Vec<_>>()
                            .join(", "),
                    ),
                    Cell::text(group_lines.len().to_string()),
                    priority_cell(highest_priority(group_lines.iter().copied())),
                    trend.map_or_else(|| Cell::text(""), Trend::cell),
                ],
            });
        }

        let selected = match select {
            Some(id) => Some(
                effects
                    .iter()
                    .find(|(_, group)| group.iter().any(|mode| mode.id == id))
                    .ok_or_else(|| format!("{id} is not a failure mode"))?,
            ),
            None => effects.iter().next(),
        };
        let detail = selected.map(|((effect, level), group)| {
            let mut fields = vec![
                ("Effect".to_owned(), Cell::text(effect.clone())),
                ("Level".to_owned(), Cell::text(level.clone())),
            ];
            for mode in group {
                fields.push((
                    format!("Failure mode {}", mode.id),
                    Cell::text(format!(
                        "{} on {}, S{}",
                        field(Some(mode), "mode"),
                        places.of(&field(Some(mode), "assignment")),
                        rating(mode, "severity")
                    )),
                ));
            }
            for line in lines_of(group) {
                fields.push((
                    format!("Cause {}", line.cause.id),
                    Cell::text(format!(
                        "{}: {}",
                        field(Some(&line.cause), "cause"),
                        self.rating_text(line)
                    )),
                ));
            }
            DetailPanel {
                title: format!("Selected effect: {effect}"),
                fields,
            }
        });

        Ok(Page {
charts: Vec::new(),
            id: "effects".to_owned(),
            title: "Effects".to_owned(),
            description: "What the failure modes lead to, how severe it is, and whether the risk went down since first rated.".to_owned(),
            actions: vec![PageAction {
                label: "New failure mode".to_owned(),
                command: "add-failure-mode".to_owned(),
            }],
            kpis: vec![
                kpi("Effects", effects.len(), "text and level", Tone::Blue),
                kpi("High severity", high, "S 7 and above", Tone::Red),
                kpi("End effects", end, "reach the end user", Tone::Orange),
                kpi("Improved", improved, "RPN lower than first rated", Tone::Green),
                kpi("Worsened", worsened, "RPN higher than first rated", Tone::Red),
            ],
            tables: vec![Table {
                title: "Effects".to_owned(),
                columns: [
                    "Effect",
                    "Level",
                    "Severity",
                    "Failure modes",
                    "Lines",
                    "Current AP",
                    "Trend",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings: if inconsistent.is_empty() {
                Vec::new()
            } else {
                vec![Finding {
                    title: "effects rated with different severities".to_owned(),
                    items: inconsistent,
                }]
            },
        })
    }

    /// Every failure cause with its type, failure mode and controls, and the causes counted
    /// by type, as in the Open FMEA HTML Causes page.
    pub fn page_causes(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let lines = self.risk_lines()?;
        let actions = grouped(rows(&self.query_quality(ACTION_TYPE, None, None)?), "cause");
        let open = |line: &RiskLine| field(Some(&line.cause), "status") != "closed";
        let mut without_prevention = Vec::new();
        let table_rows = lines
            .iter()
            .map(|line| {
                let cause = &line.cause;
                if cause.text("prevention").is_none() {
                    without_prevention.push(format!(
                        "{} {} (O{})",
                        cause.id,
                        field(Some(cause), "cause"),
                        line.occurrence
                    ));
                }
                TableRow {
                    id: cause.id.clone(),
                    cells: vec![
                        Cell::Link(cause.id.clone()),
                        Cell::text(field(Some(cause), "cause")),
                        Cell::text(field(Some(cause), "cause_type")),
                        Cell::Link(field(Some(cause), "failure_mode")),
                        Cell::text(field(Some(cause), "prevention")),
                        Cell::text(line.occurrence.to_string()),
                        Cell::Link(field(Some(cause), "detection_control")),
                        priority_cell(line.priority()),
                        Cell::pill(field(Some(cause), "status")),
                        Cell::text(actions.get(&cause.id).map_or(0, Vec::len).to_string()),
                    ],
                }
            })
            .collect();
        // A row of the second table: the causes of one type.
        let of_type = select.filter(|id| CAUSE_TYPES.contains(id));
        let type_table = of_type.map(|cause_type| {
            let mut found = Vec::new();
            for line in &lines {
                let cause = &line.cause;
                if field(Some(cause), "cause_type") != cause_type {
                    continue;
                }
                found.push(TableRow {
                    id: cause.id.clone(),
                    cells: vec![
                        Cell::Link(cause.id.clone()),
                        Cell::text(field(Some(cause), "cause")),
                        priority_cell(line.priority()),
                        Cell::pill(field(Some(cause), "status")),
                    ],
                });
            }
            Table {
                title: format!("Causes of type {cause_type}"),
                columns: ["ID", "Cause", "AP", "Status"].map(str::to_owned).to_vec(),
                rows: found,
            }
        });
        let type_rows = CAUSE_TYPES
            .iter()
            .map(|cause_type| {
                let of_type = lines
                    .iter()
                    .filter(|line| field(Some(&line.cause), "cause_type") == *cause_type)
                    .collect::<Vec<_>>();
                TableRow {
                    id: (*cause_type).to_owned(),
                    cells: vec![
                        Cell::text(*cause_type),
                        Cell::text(of_type.len().to_string()),
                        Cell::text(of_type.iter().filter(|line| open(line)).count().to_string()),
                        Cell::text(
                            of_type
                                .iter()
                                .filter(|line| line.priority() == "H")
                                .count()
                                .to_string(),
                        ),
                        Cell::text(
                            of_type
                                .iter()
                                .map(|line| line.occurrence)
                                .max()
                                .map(|occurrence| occurrence.to_string())
                                .unwrap_or_default(),
                        ),
                    ],
                }
            })
            .collect();

        let selected = match select {
            Some(cause_type) if of_type.is_some() => lines
                .iter()
                .find(|line| field(Some(&line.cause), "cause_type") == cause_type),
            Some(id) => Some(
                lines
                    .iter()
                    .find(|line| line.cause.id == id)
                    .ok_or_else(|| format!("{id} is not a failure cause"))?,
            ),
            None => lines.first(),
        };
        let detail = selected.map(|line| {
            let cause = &line.cause;
            let mut fields = vec![
                ("Cause".to_owned(), Cell::text(field(Some(cause), "cause"))),
                (
                    "Type".to_owned(),
                    Cell::text(field(Some(cause), "cause_type")),
                ),
                (
                    "Failure mode".to_owned(),
                    Cell::text(format!(
                        "{} {} -> {}",
                        field(Some(cause), "failure_mode"),
                        field(line.mode.as_ref(), "mode"),
                        field(line.mode.as_ref(), "effect")
                    )),
                ),
                ("Rating".to_owned(), Cell::text(self.rating_text(line))),
                (
                    "Prevention".to_owned(),
                    Cell::text(field(Some(cause), "prevention")),
                ),
                (
                    "Detection control".to_owned(),
                    Cell::text(field(Some(cause), "detection_control")),
                ),
                (
                    "Status".to_owned(),
                    Cell::pill(field(Some(cause), "status")),
                ),
            ];
            for action in actions.get(&cause.id).map(Vec::as_slice).unwrap_or(&[]) {
                fields.push((
                    format!("Action {}", action.id),
                    Cell::text(format!(
                        "{} ({}, due {})",
                        field(Some(action), "title"),
                        field(Some(action), "status"),
                        field(Some(action), "due")
                    )),
                ));
            }
            DetailPanel {
                title: format!("Selected cause {}", cause.id),
                fields,
            }
        });

        Ok(Page {
            charts: Vec::new(),
            id: "causes".to_owned(),
            title: "Causes".to_owned(),
            description: "Failure causes by type, with their prevention and detection controls."
                .to_owned(),
            actions: vec![
                PageAction {
                    label: "New cause".to_owned(),
                    command: "add-failure-cause".to_owned(),
                },
                PageAction {
                    label: "Rate cause".to_owned(),
                    command: "rate-failure-cause".to_owned(),
                },
            ],
            kpis: vec![
                kpi("Causes", lines.len(), "all", Tone::Blue),
                kpi(
                    "High occurrence",
                    lines.iter().filter(|line| line.occurrence >= 7).count(),
                    "O 7 and above",
                    Tone::Orange,
                ),
                kpi(
                    "Without prevention",
                    without_prevention.len(),
                    "no prevention control",
                    Tone::Red,
                ),
                kpi(
                    "Without detection control",
                    lines
                        .iter()
                        .filter(|line| line.cause.text("detection_control").is_none())
                        .count(),
                    "no Control Plan control",
                    Tone::Orange,
                ),
                kpi(
                    "Open",
                    lines.iter().filter(|line| open(line)).count(),
                    "not closed",
                    Tone::Orange,
                ),
            ],
            tables: [
                Table {
                    title: "Causes".to_owned(),
                    columns: [
                        "ID",
                        "Cause",
                        "Type",
                        "Failure mode",
                        "Prevention",
                        "O",
                        "Detection control",
                        "AP",
                        "Status",
                        "Actions",
                    ]
                    .map(str::to_owned)
                    .to_vec(),
                    rows: table_rows,
                },
                Table {
                    title: "Causes by type".to_owned(),
                    columns: ["Type", "Causes", "Open", "AP H", "Highest O"]
                        .map(str::to_owned)
                        .to_vec(),
                    rows: type_rows,
                },
            ]
            .into_iter()
            .chain(type_table)
            .collect(),
            detail,
            findings: if without_prevention.is_empty() {
                Vec::new()
            } else {
                vec![Finding {
                    title: "causes without a prevention control".to_owned(),
                    items: without_prevention,
                }]
            },
        })
    }
}
