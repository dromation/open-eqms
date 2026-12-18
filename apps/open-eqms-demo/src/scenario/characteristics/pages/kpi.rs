//! The KPIs: each one counted from named records, judged against its target. A KPI says how
//! it is computed and which records it counts, so a value can be traced (PRS-000 Section 23).

use super::super::*;
use super::{field, rows};
use crate::evidence_model::VALIDATION_TYPE;
use crate::fmea_model::ACTION_TYPE;
use crate::kpi_model::{evaluate, Definition, Direction, State, CATALOGUE, KPI_TARGET_TYPE};
use crate::msa_model::{gage_rr, MSA_STUDY_TYPE};
use crate::quality_model::CONTROL_TYPE;
use crate::spc_model::{
    capability, control_chart, figure, parse_requirement, ppk_trend, ChartKind,
};
use crate::view_model::{Cell, DetailPanel, Finding, Kpi, Page, PageAction, Table, TableRow, Tone};

/// An activity's id with what it made and scrapped.
type IdentifiedEvent = (String, crate::activity_model::Event);

/// What one KPI counts right now.
struct Measured {
    value: Option<f64>,
    /// In words: "3 of 4 actions".
    basis: String,
    /// The records behind the figure that need a look (or all of them for a count).
    records: Vec<String>,
}

fn share(part: usize, whole: usize, what: &str, records: Vec<String>) -> Measured {
    Measured {
        value: (whole > 0).then(|| 100.0 * part as f64 / whole as f64),
        basis: if whole == 0 {
            format!("no {what} yet")
        } else {
            format!("{part} of {whole} {what}")
        },
        records,
    }
}

fn count(records: Vec<String>, one: &str, many: &str) -> Measured {
    let what = if records.len() == 1 { one } else { many };
    Measured {
        value: Some(records.len() as f64),
        basis: format!("{} {what}", records.len()),
        records,
    }
}

fn is_done(action: &Row) -> bool {
    matches!(
        field(Some(action), "status").as_str(),
        "completed" | "closed"
    )
}

fn tone_of(state: State) -> Tone {
    match state {
        State::OnTarget => Tone::Green,
        State::Watch => Tone::Orange,
        State::OffTarget => Tone::Red,
        State::NoData => Tone::Blue,
    }
}

fn value_text(definition: &Definition, value: Option<f64>) -> String {
    value.map_or_else(
        || "-".to_owned(),
        |value| {
            format!(
                "{}{}",
                figure((value * 10.0).round() / 10.0),
                definition.unit
            )
        },
    )
}

fn target_text(definition: &Definition, target: f64) -> String {
    let sign = match definition.direction {
        Direction::HigherIsBetter => ">=",
        Direction::LowerIsBetter => "<=",
    };
    format!("{sign} {}{}", figure(target), definition.unit)
}

impl DemoApp {
    fn measure(&self, definition: &Definition) -> Result<Measured, String> {
        Ok(match definition.id {
            "risk-ap-high" => count(
                self.risk_lines()?
                    .iter()
                    .filter(|line| line.priority() == "H")
                    .map(|line| line.cause.id.clone())
                    .collect(),
                "line with Action Priority H",
                "lines with Action Priority H",
            ),
            "actions-done" => {
                let actions = rows(&self.query_quality(ACTION_TYPE, None, None)?)
                    .into_iter()
                    .filter(|action| field(Some(action), "status") != "cancelled")
                    .collect::<Vec<_>>();
                let open = actions
                    .iter()
                    .filter(|action| !is_done(action))
                    .map(|action| action.id.clone())
                    .collect();
                share(
                    actions.iter().filter(|action| is_done(action)).count(),
                    actions.len(),
                    "actions done",
                    open,
                )
            }
            "actions-validated" => {
                let done = rows(&self.query_quality(ACTION_TYPE, None, None)?)
                    .into_iter()
                    .filter(is_done)
                    .collect::<Vec<_>>();
                let validations = rows(&self.query_quality(VALIDATION_TYPE, None, None)?);
                let newest = |action: &Row| {
                    validations
                        .iter()
                        .filter(|validation| field(Some(validation), "action") == action.id)
                        .max_by(|left, right| {
                            field(Some(left), "date")
                                .cmp(&field(Some(right), "date"))
                                .then_with(|| crate::ids::in_order(&left.id, &right.id))
                        })
                        .map(|validation| field(Some(validation), "result"))
                };
                let unproved = done
                    .iter()
                    .filter(|action| newest(action).as_deref() != Some("effective"))
                    .map(|action| action.id.clone())
                    .collect::<Vec<_>>();
                share(
                    done.len() - unproved.len(),
                    done.len(),
                    "done actions proved effective",
                    unproved,
                )
            }
            "control-gaps" => {
                let active = Predicate::Not(Box::new(Predicate::Exists {
                    field: "ended_at".to_owned(),
                }));
                let assignments = rows(&self.query_quality(ASSIGNMENT_TYPE, None, Some(active))?);
                let characteristics = by_id_rows(rows(&self.query_quality(
                    CHARACTERISTIC_TYPE,
                    None,
                    None,
                )?));
                let controls = rows(&self.query_quality(CONTROL_TYPE, None, None)?);
                count(
                    assignments
                        .iter()
                        .filter(|assignment| {
                            let class = field(
                                characteristics.get(&field(Some(assignment), "characteristic")),
                                "significance",
                            );
                            super::super::control_plan::NEEDS_CONTROL.contains(&class.as_str())
                                && !controls.iter().any(|control| {
                                    field(Some(control), "assignment") == assignment.id
                                })
                        })
                        .map(|assignment| assignment.id.clone())
                        .collect(),
                    "special characteristic without a control",
                    "special characteristics without a control",
                )
            }
            "gauges-in-service" => {
                let controls = rows(&self.query_quality(CONTROL_TYPE, None, None)?);
                let gauged = controls
                    .iter()
                    .filter_map(|control| {
                        self.control_gauge(control)
                            .map(|(gauge, asset)| (control, gauge, asset))
                    })
                    .collect::<Vec<_>>();
                let out = gauged
                    .iter()
                    .filter(|(_, _, asset)| {
                        asset
                            .as_ref()
                            .and_then(|asset| asset.text("status"))
                            .as_deref()
                            != Some("in_service")
                    })
                    .map(|(control, gauge, _)| format!("{} ({gauge})", control.id))
                    .collect::<Vec<_>>();
                share(
                    gauged.len() - out.len(),
                    gauged.len(),
                    "gauges in service",
                    out,
                )
            }
            "cpk-capable" => {
                let values = self.numeric_values()?;
                let assignments = rows(&self.query_quality(ASSIGNMENT_TYPE, None, None)?);
                let mut with_index = Vec::new();
                for (id, values) in &values {
                    let limits = parse_requirement(&field(
                        assignments.iter().find(|assignment| assignment.id == *id),
                        "requirement",
                    ));
                    let index = control_chart(values, ChartKind::Individuals)
                        .and_then(|chart| capability(values, chart.sigma_within, limits))
                        .and_then(|found| found.cpk);
                    if let Some(index) = index {
                        with_index.push((id.clone(), index));
                    }
                }
                let low = with_index
                    .iter()
                    .filter(|(_, index)| *index < 1.33)
                    .map(|(id, index)| format!("{id} (Cpk {})", figure(*index)))
                    .collect::<Vec<_>>();
                share(
                    with_index.len() - low.len(),
                    with_index.len(),
                    "charted characteristics capable",
                    low,
                )
            }
            "ppk-falling" => {
                let values = self.numeric_values()?;
                let assignments = rows(&self.query_quality(ASSIGNMENT_TYPE, None, None)?);
                let falling = values
                    .iter()
                    .filter(|(id, values)| {
                        let limits = parse_requirement(&field(
                            assignments.iter().find(|assignment| assignment.id == **id),
                            "requirement",
                        ));
                        ppk_trend(values, limits).is_some_and(|trend| trend.at_risk())
                    })
                    .map(|(id, _)| id.clone())
                    .collect();
                count(
                    falling,
                    "characteristic whose Ppk is falling",
                    "characteristics whose Ppk is falling",
                )
            }
            "msa-acceptable" => {
                let studies = rows(&self.query_quality(MSA_STUDY_TYPE, None, None)?);
                let mut rejected = Vec::new();
                for study in &studies {
                    let found = gage_rr(&super::msa::study_of(study)?);
                    if found.percent(found.grr) > 30.0 {
                        rejected.push(study.id.clone());
                    }
                }
                share(
                    studies.len() - rejected.len(),
                    studies.len(),
                    "studies not rejected",
                    rejected,
                )
            }
            "machines-available" => {
                let all = self.read_operations()?;
                let stopped = all
                    .machines
                    .iter()
                    .filter(|machine| machine.in_maintenance() || machine.out_of_service())
                    .map(|machine| machine.row.id.clone())
                    .collect::<Vec<_>>();
                share(
                    all.machines.len() - stopped.len(),
                    all.machines.len(),
                    "machines available",
                    stopped,
                )
            }
            "corrective-open" => count(
                self.read_operations()?
                    .maintenance
                    .iter()
                    .filter(|record| {
                        record.text("kind").as_deref() == Some("corrective")
                            && matches!(
                                record.text("status").as_deref(),
                                Some("planned" | "in_progress")
                            )
                    })
                    .map(|record| record.id.clone())
                    .collect(),
                "corrective maintenance open",
                "corrective maintenances open",
            ),
            "first-pass-yield" => {
                let (events, stand_out) = self.activity_events()?;
                let produced = events.iter().map(|(_, event)| event.produced).sum::<f64>();
                let scrap = events.iter().map(|(_, event)| event.scrap).sum::<f64>();
                Measured {
                    value: (produced + scrap > 0.0).then(|| 100.0 * produced / (produced + scrap)),
                    basis: if produced + scrap > 0.0 {
                        format!(
                            "{} good of {} made, {} scrapped",
                            figure(produced),
                            figure(produced + scrap),
                            figure(scrap)
                        )
                    } else {
                        "no activity with output yet".to_owned()
                    },
                    records: stand_out,
                }
            }
            "scrap-stands-out" => {
                let (_, stand_out) = self.activity_events()?;
                count(
                    stand_out,
                    "activity whose scrap stands out",
                    "activities whose scrap stands out",
                )
            }
            "orders-blocked" => {
                let all = self.read_operations()?;
                let blocked = all
                    .orders
                    .iter()
                    .filter(|order| {
                        matches!(
                            order.text("status").as_deref(),
                            Some("planned" | "in_progress")
                        ) && order
                            .text("machine")
                            .and_then(|id| all.machines.iter().find(|m| m.row.id == id))
                            .is_some_and(|machine| {
                                machine.in_maintenance() || machine.out_of_service()
                            })
                    })
                    .map(|order| order.id.clone())
                    .collect();
                count(
                    blocked,
                    "open order on a stopped machine",
                    "open orders on a stopped machine",
                )
            }
            other => return Err(format!("no way to count {other}")),
        })
    }

    /// The KPIs that are off target: id, area, name and why, for the command center.
    /// The activities in the order they happened, with their ids, and the ids of those whose
    /// scrap stands out.
    fn activity_events(&self) -> Result<(Vec<IdentifiedEvent>, Vec<String>), String> {
        let events = self
            .read_activities()?
            .into_iter()
            .map(|row| {
                let event = crate::activity_model::Event {
                    kind: field(Some(&row), "kind"),
                    produced: row.number("produced").unwrap_or(0.0),
                    scrap: row.number("scrap").unwrap_or(0.0),
                };
                (row.id, event)
            })
            .collect::<Vec<_>>();
        let found = crate::activity_model::analyse(
            &events
                .iter()
                .map(|(_, event)| event.clone())
                .collect::<Vec<_>>(),
        );
        let stand_out = found
            .stand_out
            .iter()
            .map(|&index| events[index].0.clone())
            .collect();
        Ok((events, stand_out))
    }

    pub(super) fn kpis_off_target(
        &self,
    ) -> Result<Vec<(String, &'static str, String, String)>, String> {
        let targets = rows(&self.query_quality(KPI_TARGET_TYPE, None, None)?);
        let mut off = Vec::new();
        for definition in &CATALOGUE {
            let measured = self.measure(definition)?;
            let (target, warning, _) = self
                .kpi_target(definition.id, &targets)
                .expect("a catalogue KPI");
            if evaluate(definition.direction, target, warning, measured.value) == State::OffTarget {
                off.push((
                    definition.id.to_owned(),
                    definition.area,
                    definition.name.to_owned(),
                    format!(
                        "{} against {} ({})",
                        value_text(definition, measured.value),
                        target_text(definition, target),
                        measured.basis
                    ),
                ));
            }
        }
        Ok(off)
    }

    pub(super) fn page_kpi(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        if let Some(id) = select {
            crate::kpi_model::definition_of(id)
                .ok_or_else(|| format!("{id} is not a KPI of the catalogue"))?;
        }
        let targets = rows(&self.query_quality(KPI_TARGET_TYPE, None, None)?);
        let mut table_rows = Vec::new();
        let mut tally = [0usize; 4];
        let mut off = Vec::new();
        let mut detail = None;
        for definition in &CATALOGUE {
            let measured = self.measure(definition)?;
            let (target, warning, set_by) = self
                .kpi_target(definition.id, &targets)
                .expect("a catalogue KPI");
            let state = evaluate(definition.direction, target, warning, measured.value);
            tally[match state {
                State::OnTarget => 0,
                State::Watch => 1,
                State::OffTarget => 2,
                State::NoData => 3,
            }] += 1;
            if state == State::OffTarget {
                off.push(format!(
                    "{}: {} against {} ({})",
                    definition.name,
                    value_text(definition, measured.value),
                    target_text(definition, target),
                    measured.basis
                ));
            }
            table_rows.push(TableRow {
                id: definition.id.to_owned(),
                cells: vec![
                    Cell::text(definition.name),
                    Cell::text(value_text(definition, measured.value)),
                    Cell::text(target_text(definition, target)),
                    Cell::Pill(state.text().to_owned(), tone_of(state)),
                    Cell::text(definition.area),
                    Cell::text(measured.basis.clone()),
                ],
            });
            if select == Some(definition.id) {
                detail = Some(DetailPanel {
                    title: format!("{}: {}", definition.id, definition.name),
                    fields: vec![
                        ("How it is counted".to_owned(), Cell::text(definition.how)),
                        ("Counted now".to_owned(), Cell::text(measured.basis.clone())),
                        (
                            "Records to look at".to_owned(),
                            Cell::text(if measured.records.is_empty() {
                                "none".to_owned()
                            } else {
                                measured.records.join(", ")
                            }),
                        ),
                        (
                            "Target".to_owned(),
                            Cell::text(format!(
                                "{}, warning at {}{} ({})",
                                target_text(definition, target),
                                figure(warning),
                                definition.unit,
                                set_by.map_or("the starting target".to_owned(), |id| format!(
                                    "set by {id}"
                                ))
                            )),
                        ),
                    ],
                });
            }
        }
        let kpi = |label: &str, value: usize, foot: &str, tone: Tone| Kpi {
            label: label.to_owned(),
            value: value.to_string(),
            foot: foot.to_owned(),
            tone,
        };
        let mut page = Page {
            id: "kpi".to_owned(),
            title: "KPIs".to_owned(),
            description: "Every figure is counted from named records and judged against a \
                          target; pick a KPI to see how and from what."
                .to_owned(),
            actions: vec![PageAction {
                label: "Set target".to_owned(),
                command: "set-kpi-target".to_owned(),
            }],
            kpis: vec![
                kpi("On target", tally[0], "of the KPIs", Tone::Green),
                kpi(
                    "Watch",
                    tally[1],
                    "between target and warning",
                    Tone::Orange,
                ),
                kpi(
                    "Off target",
                    tally[2],
                    "need action",
                    if tally[2] == 0 {
                        Tone::Green
                    } else {
                        Tone::Red
                    },
                ),
                kpi("No data", tally[3], "nothing to count yet", Tone::Blue),
            ],
            charts: Vec::new(),
            tables: vec![Table {
                title: "Key performance indicators".to_owned(),
                columns: ["KPI", "Value", "Target", "Status", "Area", "Counted"]
                    .map(str::to_owned)
                    .to_vec(),
                rows: table_rows,
            }],
            detail,
            findings: Vec::new(),
        };
        if !off.is_empty() {
            page.findings.push(Finding {
                title: "off target".to_owned(),
                items: off,
            });
        }
        Ok(page)
    }
}

fn by_id_rows(rows: Vec<Row>) -> BTreeMap<String, Row> {
    rows.into_iter().map(|row| (row.id.clone(), row)).collect()
}
