//! The home page as the command center of the owner's Open-EQMS M1 design (`open_eqms.html`):
//! KPI cards that turn green when all is clear, a list of what needs attention ranked most
//! severe first, and how many findings each menu area has. Every number is counted from named
//! records, and every attention row names the record and the page that explains it (PRS-000
//! Section 23: traceable scores, never arbitrary ones).

use super::*;
use crate::evidence_model::{EVIDENCE_TYPE, VALIDATION_TYPE};

/// One row of the attention list.
struct Attention {
    high: bool,
    area: &'static str,
    id: String,
    what: String,
    why: String,
    look: String,
}

/// A KPI that is green when nothing needs doing.
fn signal(label: &str, value: String, count: usize, busy: &str, clear: &str, tone: Tone) -> Kpi {
    Kpi {
        label: label.to_owned(),
        value,
        foot: if count == 0 { clear } else { busy }.to_owned(),
        tone: if count == 0 { Tone::Green } else { tone },
    }
}

fn is_open_action(action: &Row) -> bool {
    matches!(
        field(Some(action), "status").as_str(),
        "open" | "in_progress"
    )
}

fn is_done_action(action: &Row) -> bool {
    matches!(
        field(Some(action), "status").as_str(),
        "completed" | "closed"
    )
}

impl DemoApp {
    pub fn page_command_center(&mut self) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        // Building a page changes nothing, so what is read once holds for all of them.
        let outer = self.reads.replace(Some(Default::default()));
        let page = self.build_command_center();
        self.reads.replace(outer);
        page
    }

    fn build_command_center(&mut self) -> Result<Page, String> {
        let reports = rows(&self.query_quality(EIGHT_D_TYPE, None, None)?);
        let actions = rows(&self.query_quality(ACTION_TYPE, None, None)?);
        let controls = rows(&self.query_quality(CONTROL_TYPE, None, None)?);
        let evidence = rows(&self.query_quality(EVIDENCE_TYPE, None, None)?);
        let validations = rows(&self.query_quality(VALIDATION_TYPE, None, None)?);
        let equipment = rows(&self.query_assets_where(None)?);
        let lines = self.risk_lines()?;
        let places = self.places()?;
        let active = Predicate::Not(Box::new(Predicate::Exists {
            field: "ended_at".to_owned(),
        }));
        let assignments = rows(&self.query_quality(ASSIGNMENT_TYPE, None, Some(active))?);
        let characteristics = by_id(rows(&self.query_quality(
            CHARACTERISTIC_TYPE,
            None,
            None,
        )?));
        let modes = grouped(
            rows(&self.query_quality(FAILURE_MODE_TYPE, None, None)?),
            "assignment",
        );
        let controlled = grouped(controls.clone(), "assignment");
        let latest_validation = |action: &Row| {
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

        let mut attention = Vec::new();
        let open_reports = reports
            .iter()
            .filter(|report| field(Some(report), "status") != "closed")
            .collect::<Vec<_>>();
        for report in &open_reports {
            attention.push(Attention {
                high: true,
                area: "Quality",
                id: report.id.clone(),
                what: field(Some(report), "title"),
                why: format!("8D {}", field(Some(report), "status").replace('_', " ")),
                look: format!("page eightd --select={}", report.id),
            });
        }
        let high_lines = lines
            .iter()
            .filter(|line| line.priority() == "H")
            .collect::<Vec<_>>();
        for line in &high_lines {
            let has_open_action = actions.iter().any(|action| {
                field(Some(action), "cause") == line.cause.id && is_open_action(action)
            });
            if !has_open_action {
                attention.push(Attention {
                    high: true,
                    area: "Risks",
                    id: line.cause.id.clone(),
                    what: field(Some(&line.cause), "cause"),
                    why: format!("AP H (RPN {}), no open action", line.rpn()),
                    look: format!("page pfmea --select={}", line.cause.id),
                });
            }
        }
        for control in &controls {
            if let Some((gauge, Some(asset))) = self.control_gauge(control) {
                let status = field(Some(&asset), "status");
                if status != "in_service" {
                    attention.push(Attention {
                        high: true,
                        area: "Maintenance",
                        id: control.id.clone(),
                        what: field(Some(control), "technique"),
                        why: format!("gauge {gauge} is {}", status.replace('_', " ")),
                        look: format!(
                            "page processctrl --select={}",
                            field(Some(control), "assignment")
                        ),
                    });
                }
            }
            let latest = evidence
                .iter()
                .filter(|row| field(Some(row), "control") == control.id)
                .max_by(|left, right| {
                    field(Some(left), "date")
                        .cmp(&field(Some(right), "date"))
                        .then_with(|| crate::ids::in_order(&left.id, &right.id))
                });
            if let Some(row) = latest.filter(|row| field(Some(row), "result") == "fail") {
                attention.push(Attention {
                    high: true,
                    area: "Quality",
                    id: control.id.clone(),
                    what: field(Some(control), "technique"),
                    why: format!("latest evidence {} failed", row.id),
                    look: format!("page evidence --select={}", row.id),
                });
            }
        }
        for assignment in &assignments {
            let value = field(Some(assignment), "value");
            let requirement = field(Some(assignment), "requirement");
            let outside = field(Some(assignment), "value_basis") != "assessed"
                && crate::tolerance::within(&value, &requirement) == Some(false);
            if outside {
                attention.push(Attention {
                    high: true,
                    area: "Quality",
                    id: assignment.id.clone(),
                    what: places.of(&assignment.id),
                    why: format!("value {value} is outside the requirement {requirement}"),
                    look: format!(
                        "page processflow --select={}",
                        field(Some(assignment), "subject")
                    ),
                });
            }
        }
        let mut gaps = 0;
        for assignment in &assignments {
            let characteristic = characteristics.get(&field(Some(assignment), "characteristic"));
            let class = field(characteristic, "significance");
            if !NEEDS_CONTROL.contains(&class.as_str()) {
                continue;
            }
            let missing = [
                (!controlled.contains_key(&assignment.id)).then_some("no control"),
                (!modes.contains_key(&assignment.id)).then_some("no PFMEA"),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
            if !missing.is_empty() {
                gaps += 1;
                attention.push(Attention {
                    high: false,
                    area: "Engineering",
                    id: assignment.id.clone(),
                    what: places.of(&assignment.id),
                    why: format!("{class}, {}", missing.join(", ")),
                    look: format!(
                        "page processflow --select={}",
                        field(Some(assignment), "subject")
                    ),
                });
            }
        }
        let mut awaiting = 0;
        for action in &actions {
            let line = lines
                .iter()
                .find(|line| line.cause.id == field(Some(action), "cause"));
            let reason = match (is_done_action(action), latest_validation(action).as_deref()) {
                (true, None) => {
                    awaiting += 1;
                    Some((false, "done, not validated".to_owned()))
                }
                (_, Some("effective")) if line.is_some_and(|line| line.priority() == "H") => {
                    Some((false, "validated effective, line still AP H".to_owned()))
                }
                (_, Some("not_effective")) => {
                    let follow_up = actions.iter().any(|other| {
                        other.id != action.id
                            && field(Some(other), "cause") == field(Some(action), "cause")
                            && is_open_action(other)
                    });
                    (!follow_up).then(|| (true, "not effective, no follow-up action".to_owned()))
                }
                _ => None,
            };
            if let Some((high, why)) = reason {
                attention.push(Attention {
                    high,
                    area: "Quality",
                    id: action.id.clone(),
                    what: field(Some(action), "title"),
                    why,
                    look: format!("page validation --select={}", action.id),
                });
            }
        }
        let equipment_down = equipment
            .iter()
            .filter(|asset| field(Some(asset), "status") != "in_service")
            .count();

        for (id, area, what, why) in self.kpis_off_target()? {
            attention.push(Attention {
                high: false,
                area,
                id: id.clone(),
                what,
                why: format!("KPI off target: {why}"),
                look: format!("page kpi --select={id}"),
            });
        }

        // Most severe first, then by menu area, then by identity.
        let area_order = ["Quality", "Risks", "Maintenance", "Engineering"];
        attention.sort_by_key(|item| {
            (
                !item.high,
                area_order.iter().position(|area| *area == item.area),
                item.id.clone(),
            )
        });
        let attention_rows = attention
            .iter()
            .map(|item| TableRow {
                id: item.id.clone(),
                cells: vec![
                    if item.high {
                        Cell::Pill("high".to_owned(), Tone::Red)
                    } else {
                        Cell::Pill("medium".to_owned(), Tone::Orange)
                    },
                    Cell::text(item.area),
                    Cell::Link(item.id.clone()),
                    Cell::text(item.what.clone()),
                    Cell::text(item.why.clone()),
                    Cell::text(item.look.clone()),
                ],
            })
            .collect();

        // Findings per menu area: every built page of the area, counted item by item.
        let mut area_rows = Vec::new();
        for section in crate::view_model::navigation() {
            for (area, items) in section.areas() {
                let pages = items
                    .iter()
                    .filter(|item| item.available)
                    .map(|item| item.id)
                    .collect::<Vec<_>>();
                // The dashboard shows this page's figures: counting it here would ask for itself.
                if pages.is_empty() || pages == ["home"] || pages == ["dashboard"] {
                    continue;
                }
                let mut findings = 0;
                let mut with_findings = Vec::new();
                for page in &pages {
                    let count = self
                        .page(page, None)?
                        .findings
                        .iter()
                        .map(|finding| finding.items.len())
                        .sum::<usize>();
                    if count > 0 {
                        findings += count;
                        with_findings.push(format!("{page} {count}"));
                    }
                }
                area_rows.push(TableRow {
                    id: area.to_owned(),
                    cells: vec![
                        Cell::text(section.title),
                        Cell::text(area),
                        Cell::text(pages.len().to_string()),
                        if findings == 0 {
                            Cell::Pill("clear".to_owned(), Tone::Green)
                        } else {
                            Cell::Pill(findings.to_string(), Tone::Orange)
                        },
                        Cell::text(with_findings.join(", ")),
                    ],
                });
            }
        }

        let open_actions = actions
            .iter()
            .filter(|action| is_open_action(action))
            .collect::<Vec<_>>();
        let earliest_due = open_actions
            .iter()
            .map(|action| field(Some(action), "due"))
            .min();
        Ok(Page {
charts: Vec::new(),
            id: "home".to_owned(),
            title: "Command center".to_owned(),
            description: if self.quality_objects.is_empty()
                && self.registration_transactions_by_asset.is_empty()
            {
                "Nothing is recorded yet. To begin: Machines, New machine; then Production, New order. For risks: Risks, New item."
            } else {
                "What needs attention now, most severe first; every number comes from named records."
            }
            .to_owned(),
            actions: vec![
                PageAction {
                    label: "Menu".to_owned(),
                    command: "navigation".to_owned(),
                },
                PageAction {
                    label: "Workspace".to_owned(),
                    command: "workspace".to_owned(),
                },
                PageAction {
                    label: "Statistics".to_owned(),
                    command: "show-statistics".to_owned(),
                },
                PageAction {
                    label: "Project folder".to_owned(),
                    command: "page projectfolder".to_owned(),
                },
            ],
            kpis: vec![
                signal(
                    "Open quality events",
                    open_reports.len().to_string(),
                    open_reports.len(),
                    "8D reports need disposition",
                    "all clear",
                    Tone::Red,
                ),
                signal(
                    "High risk lines",
                    high_lines.len().to_string(),
                    high_lines.len(),
                    "FMEA lines at AP H",
                    "none at AP H",
                    Tone::Red,
                ),
                signal(
                    "Open actions",
                    open_actions.len().to_string(),
                    open_actions.len(),
                    &earliest_due
                        .map(|due| format!("earliest due {due}"))
                        .unwrap_or_default(),
                    "none open",
                    Tone::Orange,
                ),
                signal(
                    "Equipment needing attention",
                    format!("{equipment_down} / {}", equipment.len()),
                    equipment_down,
                    "not in service",
                    "all in service",
                    Tone::Orange,
                ),
                signal(
                    "Awaiting validation",
                    awaiting.to_string(),
                    awaiting,
                    "done actions not validated",
                    "nothing waiting",
                    Tone::Orange,
                ),
                signal(
                    "Coverage gaps",
                    gaps.to_string(),
                    gaps,
                    "significant, no control or PFMEA",
                    "all covered",
                    Tone::Red,
                ),
            ],
            tables: vec![
                Table {
                    title: "Needs attention (most severe first)".to_owned(),
                    columns: ["Severity", "Area", "ID", "What", "Why", "Look at"]
                        .map(str::to_owned)
                        .to_vec(),
                    rows: attention_rows,
                },
                Table {
                    title: "Findings by menu area".to_owned(),
                    columns: ["Group", "Area", "Pages", "Finding items", "Where"]
                        .map(str::to_owned)
                        .to_vec(),
                    rows: area_rows,
                },
            ],
            detail: None,
            findings: Vec::new(),
        })
    }
}
