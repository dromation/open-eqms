//! RISK & INSIGHTS pages after the owner's Open FMEA HTML application: Risk Trajectory and
//! Change Impact. The trajectory replays each PFMEA line's ratings from the history library;
//! the impact follows the dependency graph through the Query Engine, the same traversal as
//! `show-impact`.

use super::elements::{highest_priority, priority_cell, Trend};
use super::*;

/// One state of a PFMEA line: the history position and command that produced it, and the
/// ratings it had from then on.
struct RatingStep {
    position: u64,
    command: String,
    severity: u8,
    occurrence: u8,
    detection: u8,
}

impl RatingStep {
    fn rpn(&self) -> u32 {
        rpn(self.severity, self.occurrence, self.detection)
    }

    fn priority(&self) -> String {
        action_priority(self.severity, self.occurrence, self.detection)
            .map(String::from)
            .unwrap_or_else(|| "?".to_owned())
    }
}

fn number(record: &open_eqms_object_runtime::types::ObjectRecord, name: &str) -> Option<u8> {
    match record.properties.get(name) {
        Some(PropertyValue::Number(value)) => Some(*value as u8),
        _ => None,
    }
}

fn signed(change: i64) -> String {
    if change > 0 {
        format!("+{change}")
    } else {
        change.to_string()
    }
}

impl DemoApp {
    /// Every distinct rating a line had, oldest first. A step is recorded whenever the cause
    /// or its failure mode changed and the ratings differ from the step before.
    fn rating_steps(&self, line: &RiskLine) -> Vec<RatingStep> {
        let cause_id = ObjectId::new(&line.cause.id);
        let mode_id = line.mode.as_ref().map(|mode| ObjectId::new(&mode.id));
        let mut positions = self
            .history
            .entries_of(&cause_id)
            .into_iter()
            .chain(
                mode_id
                    .iter()
                    .flat_map(|id| self.history.entries_of(id).into_iter()),
            )
            .map(|entry| (entry.position, entry.cause.clone()))
            .collect::<Vec<_>>();
        positions.sort();
        positions.dedup_by_key(|(position, _)| *position);
        // A past view must not show ratings made after the point it looks at.
        if let Some(view) = self.view_position {
            positions.retain(|(position, _)| *position <= view);
        }

        let mut steps = Vec::<RatingStep>::new();
        for (position, command) in positions {
            let Some(cause) = self.history.object_at(&cause_id, position) else {
                continue;
            };
            let severity = mode_id
                .as_ref()
                .and_then(|id| self.history.object_at(id, position))
                .and_then(|mode| number(mode, "severity"));
            let (Some(severity), Some(occurrence), Some(detection)) = (
                severity,
                number(cause, "occurrence"),
                number(cause, "detection"),
            ) else {
                continue;
            };
            if steps.last().is_some_and(|last| {
                (last.severity, last.occurrence, last.detection)
                    == (severity, occurrence, detection)
            }) {
                continue;
            }
            steps.push(RatingStep {
                position,
                command,
                severity,
                occurrence,
                detection,
            });
        }
        steps
    }

    /// How each PFMEA line's risk moved since it was first rated, as in the Open FMEA HTML
    /// Risk Trajectory page.
    pub fn page_risk_trajectory(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let lines = self.risk_lines()?;
        let trajectories = lines
            .iter()
            .map(|line| (line, self.rating_steps(line)))
            .collect::<Vec<_>>();

        let (mut improved, mut worsened, mut unchanged) = (0, 0, 0);
        let (mut first_total, mut now_total) = (0i64, 0i64);
        let mut risen = Vec::new();
        let mut priorities = BTreeMap::<(String, bool), usize>::new();
        let mut table_rows = Vec::new();
        for (line, steps) in &trajectories {
            let now = line.rpn();
            let first = steps.first().map_or(now, RatingStep::rpn);
            let first_priority = steps
                .first()
                .map_or_else(|| line.priority(), RatingStep::priority);
            *priorities
                .entry((first_priority.clone(), false))
                .or_default() += 1;
            *priorities.entry((line.priority(), true)).or_default() += 1;
            first_total += i64::from(first);
            now_total += i64::from(now);
            let trend = Trend::of(first, now);
            match trend {
                Trend::Improved => improved += 1,
                Trend::Worsened => {
                    worsened += 1;
                    risen.push(format!(
                        "{} {}: RPN {first} -> {now}",
                        line.cause.id,
                        field(Some(&line.cause), "cause")
                    ));
                }
                Trend::Unchanged => unchanged += 1,
            }
            table_rows.push(TableRow {
                id: line.cause.id.clone(),
                cells: vec![
                    Cell::Link(line.cause.id.clone()),
                    Cell::text(field(Some(&line.cause), "cause")),
                    Cell::Link(field(Some(&line.cause), "failure_mode")),
                    Cell::text(
                        steps
                            .iter()
                            .map(|step| step.rpn().to_string())
                            .collect::<Vec<_>>()
                            .join(" > "),
                    ),
                    Cell::text(first.to_string()),
                    Cell::text(now.to_string()),
                    Cell::text(signed(i64::from(now) - i64::from(first))),
                    if first_priority == line.priority() {
                        priority_cell(line.priority())
                    } else {
                        Cell::Pill(
                            format!("{first_priority} > {}", line.priority()),
                            Tone::for_priority(&line.priority()),
                        )
                    },
                    Cell::text(steps.len().saturating_sub(1).to_string()),
                    trend.cell(),
                ],
            });
        }
        let priority_rows = ["H", "M", "L"]
            .iter()
            .map(|priority| {
                let count = |now: bool| {
                    priorities
                        .get(&((*priority).to_owned(), now))
                        .copied()
                        .unwrap_or(0)
                        .to_string()
                };
                TableRow {
                    id: (*priority).to_owned(),
                    cells: vec![
                        priority_cell((*priority).to_owned()),
                        Cell::text(count(false)),
                        Cell::text(count(true)),
                    ],
                }
            })
            .collect();

        // A row of the second table: the lines that are now at one action priority.
        let of_priority = select.filter(|id| ["H", "M", "L"].contains(id));
        let priority_table = of_priority.map(|priority| Table {
            title: format!("Lines now at AP {priority}"),
            columns: ["ID", "Cause", "RPN"].map(str::to_owned).to_vec(),
            rows: trajectories
                .iter()
                .filter(|(line, _)| line.priority() == priority)
                .map(|(line, _)| TableRow {
                    id: line.cause.id.clone(),
                    cells: vec![
                        Cell::Link(line.cause.id.clone()),
                        Cell::text(field(Some(&line.cause), "cause")),
                        Cell::text(line.rpn().to_string()),
                    ],
                })
                .collect(),
        });
        let selected = match select {
            Some(priority) if of_priority.is_some() => trajectories
                .iter()
                .find(|(line, _)| line.priority() == priority),
            Some(id) => Some(
                trajectories
                    .iter()
                    .find(|(line, _)| line.cause.id == id)
                    .ok_or_else(|| format!("{id} is not a failure cause"))?,
            ),
            None => trajectories.first(),
        };
        let detail = selected.map(|(line, steps)| {
            let mut fields = vec![(
                "Line".to_owned(),
                Cell::text(format!(
                    "{} -> {} {}",
                    field(Some(&line.cause), "cause"),
                    field(Some(&line.cause), "failure_mode"),
                    field(line.mode.as_ref(), "mode")
                )),
            )];
            for (index, step) in steps.iter().enumerate() {
                fields.push((
                    format!(
                        "{}. position {} ({})",
                        index + 1,
                        step.position,
                        step.command
                    ),
                    Cell::text(format!(
                        "S{} O{} D{}, RPN {} ({}), AP {}",
                        step.severity,
                        step.occurrence,
                        step.detection,
                        step.rpn(),
                        rpn_level(step.rpn()),
                        step.priority()
                    )),
                ));
            }
            DetailPanel {
                title: format!("Selected line {}", line.cause.id),
                fields,
            }
        });

        Ok(Page {
charts: Vec::new(),
            id: "risktrajectory".to_owned(),
            title: "Risk Trajectory".to_owned(),
            description: "How each PFMEA line's risk moved since it was first rated, step by step from the history.".to_owned(),
            actions: vec![
                PageAction {
                    label: "Re-rate line".to_owned(),
                    command: "rate-failure-cause".to_owned(),
                },
                PageAction {
                    label: "Risk Matrix".to_owned(),
                    command: "page riskmatrix".to_owned(),
                },
            ],
            kpis: vec![
                kpi("Lines", lines.len(), "rated", Tone::Blue),
                kpi("Improved", improved, "RPN lower than first", Tone::Green),
                kpi("Worsened", worsened, "RPN higher than first", Tone::Red),
                kpi("Unchanged", unchanged, "as first rated", Tone::Blue),
                Kpi {
                    label: "Total RPN".to_owned(),
                    value: format!("{first_total} > {now_total}"),
                    foot: format!("{} since first rated", signed(now_total - first_total)),
                    tone: if now_total < first_total {
                        Tone::Green
                    } else if now_total > first_total {
                        Tone::Red
                    } else {
                        Tone::Blue
                    },
                },
            ],
            tables: [
                Table {
                    title: "Trajectory per line (RPN at each change)".to_owned(),
                    columns: [
                        "ID",
                        "Cause",
                        "Failure mode",
                        "RPN path",
                        "First",
                        "Now",
                        "Change",
                        "AP",
                        "Re-ratings",
                        "Trend",
                    ]
                    .map(str::to_owned)
                    .to_vec(),
                    rows: table_rows,
                },
                Table {
                    title: "Action priority, first rating and now".to_owned(),
                    columns: ["AP", "First", "Now"].map(str::to_owned).to_vec(),
                    rows: priority_rows,
                },
            ]
            .into_iter()
            .chain(priority_table)
            .collect(),
            detail,
            findings: if risen.is_empty() {
                Vec::new()
            } else {
                vec![Finding {
                    title: "lines whose RPN rose since first rated".to_owned(),
                    items: risen,
                }]
            },
        })
    }

    /// What a change to one assignment reaches through the dependencies, and what it depends
    /// on, as in the Open FMEA HTML Change Impact page. `select` is an assignment.
    pub fn page_change_impact(&mut self, select: Option<&str>) -> Result<Page, String> {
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
        let dependencies = rows(&self.query_quality(DEPENDENCY_TYPE, None, None)?);
        let lines = self.risk_lines()?;
        let places = self.places()?;
        let class_of = |assignment_id: &str| {
            field(
                characteristics.get(&field(
                    places.assignments.get(assignment_id),
                    "characteristic",
                )),
                "significance",
            )
        };
        let significant =
            |assignment_id: &str| NEEDS_CONTROL.contains(&class_of(assignment_id).as_str());
        let evidence = |from: &str, to: &str, kind: &str| {
            dependencies
                .iter()
                .find(|dependency| {
                    field(Some(dependency), "from") == from
                        && field(Some(dependency), "to") == to
                        && field(Some(dependency), "kind") == kind
                })
                .map(|dependency| field(Some(dependency), "evidence_status"))
                .unwrap_or_default()
        };

        // Reached assignments with their depth and the edge (from, to, kind) that reached them.
        type Reached = Vec<(String, usize, (String, String, String))>;
        let reach = |id: &str, direction: TraversalDirection| -> Result<Reached, String> {
            Ok(rows(&self.query_graph(
                TraversalSpec::new(direction, DEFAULT_IMPACT_DEPTH, BTreeSet::new()),
                super::super::by_id(id),
            )?)
            .into_iter()
            .filter_map(|row| {
                let position = row.traversal?;
                let hop = position.reached_by.filter(|_| position.depth > 0)?;
                let edge = match hop.direction {
                    TraversalDirection::Outbound => {
                        (hop.from_record_id, row.id.clone(), hop.relation_type)
                    }
                    _ => (row.id.clone(), hop.from_record_id, hop.relation_type),
                };
                Some((row.id, position.depth, edge))
            })
            .collect())
        };
        let mut impacts = BTreeMap::new();
        for assignment in &assignments {
            impacts.insert(
                assignment.id.clone(),
                (
                    reach(&assignment.id, TraversalDirection::Outbound)?,
                    reach(&assignment.id, TraversalDirection::Inbound)?,
                ),
            );
        }

        let (mut driving, mut reaching_significant) = (0, 0);
        let mut table_rows = Vec::new();
        for assignment in &assignments {
            let (downstream, upstream) = &impacts[&assignment.id];
            let significant_reached = downstream
                .iter()
                .filter(|(id, _, _)| significant(id))
                .count();
            if !downstream.is_empty() {
                driving += 1;
            }
            if significant_reached > 0 {
                reaching_significant += 1;
            }
            let reached_lines = lines.iter().filter(|line| {
                let on = field(line.mode.as_ref(), "assignment");
                downstream.iter().any(|(id, _, _)| *id == on)
            });
            let class = class_of(&assignment.id);
            table_rows.push(TableRow {
                id: assignment.id.clone(),
                cells: vec![
                    Cell::Link(assignment.id.clone()),
                    Cell::text(places.of(&assignment.id)),
                    if class.is_empty() || class == "none" {
                        Cell::text("")
                    } else {
                        Cell::pill(class)
                    },
                    Cell::text(downstream.len().to_string()),
                    Cell::text(upstream.len().to_string()),
                    Cell::text(significant_reached.to_string()),
                    priority_cell(highest_priority(reached_lines)),
                ],
            });
        }

        let hypothesized = dependencies
            .iter()
            .filter(|dependency| field(Some(dependency), "evidence_status") == "hypothesized")
            .filter(|dependency| significant(&field(Some(dependency), "to")))
            .map(|dependency| {
                let to = field(Some(dependency), "to");
                format!(
                    "{}: {} --{}--> {} [{}]",
                    dependency.id,
                    places.of(&field(Some(dependency), "from")),
                    field(Some(dependency), "kind"),
                    places.of(&to),
                    class_of(&to)
                )
            })
            .collect::<Vec<_>>();

        let selected = match select {
            Some(id) => Some(
                assignments
                    .iter()
                    .find(|assignment| assignment.id == id)
                    .ok_or_else(|| format!("{id} is not an active assignment"))?,
            ),
            None => assignments
                .iter()
                .find(|assignment| !impacts[&assignment.id].0.is_empty())
                .or(assignments.first()),
        };
        let detail = selected.map(|assignment| {
            let (downstream, upstream) = &impacts[&assignment.id];
            let describe =
                |(id, depth, (from, to, kind)): &(String, usize, (String, String, String))| {
                    let class = class_of(id);
                    (
                        format!("{id} (depth {depth})"),
                        Cell::text(format!(
                            "{}{} via {from} --{kind}/{}--> {to}",
                            places.of(id),
                            if class.is_empty() || class == "none" {
                                String::new()
                            } else {
                                format!(" [{class}]")
                            },
                            evidence(from, to, kind)
                        )),
                    )
                };
            let mut fields = vec![("Changing".to_owned(), Cell::text(places.of(&assignment.id)))];
            fields.push((
                "Reaches".to_owned(),
                Cell::text(if downstream.is_empty() {
                    "nothing".to_owned()
                } else {
                    format!("{} assignment(s)", downstream.len())
                }),
            ));
            fields.extend(downstream.iter().map(describe));
            fields.push((
                "Depends on".to_owned(),
                Cell::text(if upstream.is_empty() {
                    "nothing".to_owned()
                } else {
                    format!("{} assignment(s)", upstream.len())
                }),
            ));
            fields.extend(upstream.iter().map(describe));
            DetailPanel {
                title: format!("Selected assignment {}", assignment.id),
                fields,
            }
        });

        Ok(Page {
charts: Vec::new(),
            id: "changeimpact".to_owned(),
            title: "Change Impact".to_owned(),
            description: "What a change to one characteristic reaches through the dependencies, and what it depends on.".to_owned(),
            actions: vec![
                PageAction {
                    label: "New dependency".to_owned(),
                    command: "add-dependency".to_owned(),
                },
                PageAction {
                    label: "Impact as text".to_owned(),
                    command: "show-impact <assignment-id> downstream".to_owned(),
                },
            ],
            kpis: vec![
                kpi("Assignments", assignments.len(), "active", Tone::Blue),
                kpi("Dependencies", dependencies.len(), "between assignments", Tone::Blue),
                kpi("Drive others", driving, "a change reaches another", Tone::Orange),
                kpi(
                    "Reach significant",
                    reaching_significant,
                    "legal, safety, special or critical",
                    Tone::Red,
                ),
                kpi(
                    "Hypothesized",
                    dependencies
                        .iter()
                        .filter(|dependency| {
                            field(Some(dependency), "evidence_status") == "hypothesized"
                        })
                        .count(),
                    "not yet confirmed",
                    Tone::Orange,
                ),
            ],
            tables: vec![Table {
                title: format!("Impact of a change (up to depth {DEFAULT_IMPACT_DEPTH})"),
                columns: [
                    "ID",
                    "Characteristic",
                    "Class",
                    "Reaches",
                    "Depends on",
                    "Significant reached",
                    "AP reached",
                ]
                .map(str::to_owned)
                .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings: if hypothesized.is_empty() {
                Vec::new()
            } else {
                vec![Finding {
                    title: "hypothesized dependencies leading to a significant characteristic (confirm or reject them)".to_owned(),
                    items: hypothesized,
                }]
            },
        })
    }
}
