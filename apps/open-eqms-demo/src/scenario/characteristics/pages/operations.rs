//! Operations, Production and Maintenance: the machines, the production orders that run on
//! them and their maintenance, after the owner's M1 design. What a machine is doing now is
//! worked out from the orders and maintenance when the page is shown; nothing of it is stored.

use super::super::*;
use super::{field, rows};
use crate::operations_model::{
    DOWNTIME_TYPE, MAINTENANCE_TYPE, PRODUCTION_ORDER_TYPE, SCRAP_TYPE, SHIFT_TYPE,
};
use crate::view_model::{Cell, Finding, Kpi, Page, PageAction, Table, TableRow, Tone};

pub(super) fn kpi(label: &str, value: impl ToString, foot: &str, tone: Tone) -> Kpi {
    Kpi {
        label: label.to_owned(),
        value: value.to_string(),
        foot: foot.to_owned(),
        tone,
    }
}

pub(super) fn action(label: &str, command: &str) -> PageAction {
    PageAction {
        label: label.to_owned(),
        command: command.to_owned(),
    }
}

fn status_cell(status: &str) -> Cell {
    Cell::Pill(
        status.replace('_', " "),
        match status {
            "in_progress" => Tone::Orange,
            "completed" => Tone::Green,
            "cancelled" => Tone::Blue,
            _ => Tone::Blue,
        },
    )
}

pub(super) fn table(title: &str, columns: &[&str], rows: Vec<TableRow>) -> Table {
    Table {
        title: title.to_owned(),
        columns: columns.iter().map(|&column| column.to_owned()).collect(),
        rows,
    }
}

/// A bar of `|` for a share of one, one per ten per cent, and the percentage.
pub(super) fn progress(done: f64, quantity: f64) -> String {
    let share = if quantity > 0.0 { done / quantity } else { 0.0 };
    format!(
        "{:<10} {:>3}%",
        "|".repeat((share * 10.0).round() as usize),
        (share * 100.0).round()
    )
}

pub(super) fn count(value: f64) -> String {
    // An empty sum is -0.0, which would be written "-0".
    format!("{:.0}", value + 0.0)
}

/// Scrap is worth looking at above 2 percent of what was made and a problem above 5.
fn scrap_tone(scrap: f64, done: f64) -> Tone {
    let share = if done + scrap > 0.0 {
        scrap / (done + scrap)
    } else {
        0.0
    };
    if share > 0.05 {
        Tone::Red
    } else if share > 0.02 {
        Tone::Orange
    } else {
        Tone::Green
    }
}

/// A machine, what its orders and maintenance say about it.
pub(super) struct Machine {
    pub(super) row: Row,
    open_orders: Vec<Row>,
    running: Vec<String>,
    maintenance: Vec<Row>,
}

impl Machine {
    fn label(&self) -> String {
        field(Some(&self.row), "identity_label")
    }

    pub(super) fn in_maintenance(&self) -> bool {
        self.maintenance
            .iter()
            .any(|record| record.text("status").as_deref() == Some("in_progress"))
    }

    pub(super) fn out_of_service(&self) -> bool {
        self.row.text("status").as_deref() == Some("out_of_service")
    }

    /// What it is doing now.
    fn now(&self) -> String {
        if self.in_maintenance() {
            "in maintenance".to_owned()
        } else if self.out_of_service() {
            "out of service".to_owned()
        } else if self.running.is_empty() {
            "idle".to_owned()
        } else {
            format!("running {}", self.running.join(", "))
        }
    }

    fn next_maintenance(&self) -> String {
        self.maintenance
            .iter()
            .filter(|record| record.text("status").as_deref() == Some("planned"))
            .filter_map(|record| record.text("planned"))
            .min()
            .unwrap_or_else(|| "-".to_owned())
    }
}

pub(super) struct Everything {
    pub(super) machines: Vec<Machine>,
    pub(super) orders: Vec<Row>,
    pub(super) maintenance: Vec<Row>,
    /// Reports of scrapped pieces and of machine downtime.
    scrap: Vec<Row>,
    downtime: Vec<Row>,
    /// How the shifts went on the orders of the production plan.
    shifts: Vec<Row>,
}

/// The words of a reason: `material_shortage` as "material shortage".
pub(super) fn reason_words(reason: &str) -> String {
    reason.replace('_', " ")
}

/// A percentage with its share of the whole, as text: "12%".
pub(super) fn percent(part: f64, whole: f64) -> String {
    if whole > 0.0 {
        // `+ 0.0` turns a -0.0 (an empty sum) into 0, which would be written "-0%".
        format!("{:.0}%", part / whole * 100.0 + 0.0)
    } else {
        "-".to_owned()
    }
}

/// Sums a number over the rows, grouped by the text of another property, largest first.
pub(super) fn totals_by(rows: &[Row], key: &str, number: &str) -> Vec<(String, f64, usize)> {
    let mut groups = BTreeMap::<String, (f64, usize)>::new();
    for row in rows {
        let entry = groups.entry(row.text(key).unwrap_or_default()).or_default();
        entry.0 += row.number(number).unwrap_or(0.0);
        entry.1 += 1;
    }
    let mut groups = groups
        .into_iter()
        .map(|(name, (sum, events))| (name, sum, events))
        .collect::<Vec<_>>();
    groups.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    groups
}

impl Everything {
    /// Pieces scrapped on one order.
    fn scrap_of(&self, order_id: &str) -> f64 {
        self.scrap
            .iter()
            .filter(|record| record.text("order").as_deref() == Some(order_id))
            .map(|record| record.number("quantity").unwrap_or(0.0))
            .sum()
    }

    /// Minutes a machine stood still, for a reason or for any.
    fn downtime_of(&self, machine_id: &str, reason: Option<&str>) -> f64 {
        self.downtime
            .iter()
            .filter(|record| record.text("machine").as_deref() == Some(machine_id))
            .filter(|record| {
                reason.is_none_or(|reason| record.text("reason").as_deref() == Some(reason))
            })
            .map(|record| record.number("minutes").unwrap_or(0.0))
            .sum()
    }

    /// Breakdowns of machines that have no corrective maintenance recorded.
    fn unrepaired(&self) -> Vec<String> {
        self.machines
            .iter()
            .filter_map(|machine| {
                let minutes = self.downtime_of(&machine.row.id, Some("breakdown"));
                let repaired = machine
                    .maintenance
                    .iter()
                    .any(|record| record.text("kind").as_deref() == Some("corrective"));
                (minutes > 0.0 && !repaired).then(|| {
                    format!(
                        "{} {}: {} minutes of breakdown, no corrective maintenance recorded",
                        machine.row.id,
                        machine.label(),
                        count(minutes)
                    )
                })
            })
            .collect()
    }

    fn machine(&self, id: &str) -> Option<&Machine> {
        self.machines.iter().find(|machine| machine.row.id == id)
    }

    /// The machine a line of the operations page is about: the machine itself, or the one
    /// the picked stop, order or maintenance is on.
    fn machine_of(&self, id: &str) -> Option<&Machine> {
        self.machine(id).or_else(|| {
            let record = self
                .downtime
                .iter()
                .chain(&self.orders)
                .chain(&self.maintenance)
                .find(|record| record.id == id)?;
            self.machine(&record.text("machine")?)
        })
    }

    fn machine_label(&self, id: &str) -> String {
        self.machine(id).map_or_else(
            || "-".to_owned(),
            |machine| format!("{} {}", id, machine.label()),
        )
    }

    /// Open work on a machine that is in maintenance or out of service.
    fn conflicts(&self) -> Vec<String> {
        let mut found = Vec::new();
        for order in &self.orders {
            let open = matches!(
                order.text("status").as_deref(),
                Some("planned" | "in_progress")
            );
            let Some(machine) = order.text("machine").and_then(|id| self.machine(&id)) else {
                continue;
            };
            if !open {
                continue;
            }
            if machine.in_maintenance() {
                found.push(format!(
                    "{} {} is {} on {} {}, which is in maintenance",
                    order.id,
                    field(Some(order), "title"),
                    order.text("status").unwrap_or_default().replace('_', " "),
                    machine.row.id,
                    machine.label()
                ));
            } else if machine.out_of_service() {
                found.push(format!(
                    "{} {} is {} on {} {}, which is out of service",
                    order.id,
                    field(Some(order), "title"),
                    order.text("status").unwrap_or_default().replace('_', " "),
                    machine.row.id,
                    machine.label()
                ));
            }
        }
        found
    }
}

impl DemoApp {
    pub(super) fn read_operations(&self) -> Result<Everything, String> {
        let assets = rows(&self.query_assets_where(None)?)
            .into_iter()
            .filter(|asset| asset.text("asset_class").as_deref() != Some("measuring_equipment"))
            .collect::<Vec<_>>();
        let mut orders = rows(&self.query_quality(PRODUCTION_ORDER_TYPE, None, None)?);
        orders.sort_by_key(|order| (field(Some(order), "due"), order.id.clone()));
        let mut maintenance = rows(&self.query_quality(MAINTENANCE_TYPE, None, None)?);
        maintenance.sort_by_key(|record| (field(Some(record), "planned"), record.id.clone()));
        let machines = assets
            .into_iter()
            .map(|row| {
                let on_it = |rows: &[Row]| {
                    rows.iter()
                        .filter(|other| other.text("machine").as_deref() == Some(row.id.as_str()))
                        .cloned()
                        .collect::<Vec<_>>()
                };
                let open_orders = on_it(&orders)
                    .into_iter()
                    .filter(|order| {
                        matches!(
                            order.text("status").as_deref(),
                            Some("planned" | "in_progress")
                        )
                    })
                    .collect::<Vec<_>>();
                let running = open_orders
                    .iter()
                    .filter(|order| order.text("status").as_deref() == Some("in_progress"))
                    .map(|order| order.id.clone())
                    .collect();
                Machine {
                    maintenance: on_it(&maintenance),
                    open_orders,
                    running,
                    row,
                }
            })
            .collect();
        let scrap = rows(&self.query_quality(SCRAP_TYPE, None, None)?);
        let downtime = rows(&self.query_quality(DOWNTIME_TYPE, None, None)?);
        let mut shifts = rows(&self.query_quality(SHIFT_TYPE, None, None)?);
        shifts.sort_by_key(|shift| {
            (
                field(Some(shift), "date"),
                field(Some(shift), "shift"),
                shift.id.clone(),
            )
        });
        Ok(Everything {
            shifts,
            machines,
            orders,
            maintenance,
            scrap,
            downtime,
        })
    }

    fn order_rows(&self, all: &Everything, orders: &[&Row]) -> Vec<TableRow> {
        orders
            .iter()
            .map(|order| {
                let (done, quantity) = (
                    order.number("done").unwrap_or(0.0),
                    order.number("quantity").unwrap_or(0.0),
                );
                TableRow {
                    id: order.id.clone(),
                    cells: vec![
                        Cell::Link(order.id.clone()),
                        Cell::text(field(Some(order), "title")),
                        Cell::text(field(Some(order), "product")),
                        Cell::text(
                            order
                                .text("machine")
                                .map_or_else(|| "-".to_owned(), |id| all.machine_label(&id)),
                        ),
                        Cell::text(format!("{} of {}", count(done), count(quantity))),
                        Cell::text(count(all.scrap_of(&order.id))),
                        Cell::text(progress(done, quantity)),
                        status_cell(&field(Some(order), "status")),
                        Cell::text(field(Some(order), "due")),
                    ],
                }
            })
            .collect()
    }

    fn maintenance_rows(&self, all: &Everything, records: &[&Row]) -> Vec<TableRow> {
        records
            .iter()
            .map(|record| TableRow {
                id: record.id.clone(),
                cells: vec![
                    Cell::Link(record.id.clone()),
                    Cell::text(field(Some(record), "title")),
                    Cell::text(
                        record
                            .text("machine")
                            .map_or_else(|| "-".to_owned(), |id| all.machine_label(&id)),
                    ),
                    Cell::text(field(Some(record), "kind")),
                    Cell::text(field(Some(record), "planned")),
                    status_cell(&field(Some(record), "status")),
                ],
            })
            .collect()
    }

    pub(super) fn page_production(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let all = self.read_operations()?;
        // A picked shift report shows the order it is about.
        let of_shift = select.and_then(|id| {
            all.shifts
                .iter()
                .find(|shift| shift.id == id)
                .map(|shift| field(Some(shift), "order"))
        });
        let select = of_shift.as_deref().or(select);
        if let Some(id) = select {
            if !all.orders.iter().any(|order| order.id == id) {
                return Err(format!("{id} is not a production order"));
            }
        }
        let with = |status: &[&str]| {
            all.orders
                .iter()
                .filter(|order| status.contains(&field(Some(order), "status").as_str()))
                .count()
        };
        let live = all
            .orders
            .iter()
            .filter(|order| order.text("status").as_deref() != Some("cancelled"))
            .collect::<Vec<_>>();
        let (done, quantity) = live.iter().fold((0.0, 0.0), |(done, quantity), order| {
            (
                done + order.number("done").unwrap_or(0.0),
                quantity + order.number("quantity").unwrap_or(0.0),
            )
        });
        let scrap = all
            .scrap
            .iter()
            .map(|record| record.number("quantity").unwrap_or(0.0))
            .sum::<f64>();
        let everything = all.orders.iter().collect::<Vec<_>>();
        let mut page = Page {
            id: "production".to_owned(),
            title: "Production".to_owned(),
            description: "Production orders in the order they are due, with how far each is."
                .to_owned(),
            actions: vec![
                action("Operations", "page operations"),
                action("Maintenance", "page maintenance"),
                action("New order", "add-production-order"),
                action("Report production", "report-production"),
                action("Report shift", "report-shift"),
                action("Report scrap", "report-scrap"),
                action("Order status", "set-order-status"),
                action(crate::registers_model::CORRECT_LABEL, "set-record order"),
            ],
            kpis: vec![
                kpi(
                    "Open orders",
                    with(&["planned", "in_progress"]),
                    "planned or running",
                    Tone::Blue,
                ),
                kpi(
                    "In progress",
                    with(&["in_progress"]),
                    "running now",
                    Tone::Orange,
                ),
                kpi("Completed", with(&["completed"]), "finished", Tone::Green),
                kpi(
                    "Pieces done",
                    format!("{} / {}", count(done), count(quantity)),
                    "of what was ordered",
                    Tone::Blue,
                ),
                kpi(
                    "Scrap",
                    count(scrap),
                    &if done + scrap > 0.0 {
                        format!("{} of what was made", percent(scrap, done + scrap))
                    } else {
                        "nothing made yet".to_owned()
                    },
                    scrap_tone(scrap, done),
                ),
            ],
            charts: Vec::new(),
            tables: vec![table(
                "Production orders",
                &[
                    "ID", "Order", "Product", "Machine", "Done", "Scrap", "Progress", "Status",
                    "Due",
                ],
                self.order_rows(&all, &everything),
            )],
            detail: None,
            findings: Vec::new(),
        };
        if all.orders.is_empty() {
            page.findings.push(Finding {
                title: "no production order yet: use New order, or add-production-order".to_owned(),
                items: Vec::new(),
            });
        }
        if all.orders.iter().any(|order| {
            ["work_order", "mix", "planned_start"]
                .iter()
                .any(|name| order.text(name).is_some())
        }) {
            page.tables.push(table(
                "Production plan",
                &[
                    "ID",
                    "Work order",
                    "Product",
                    "Mix",
                    "Line",
                    "Planned start",
                    "Planned end",
                    "Last shift",
                    "Status",
                ],
                all.orders
                    .iter()
                    .map(|order| {
                        let last = all.shifts.iter().rfind(|shift| {
                            shift.text("order").as_deref() == Some(order.id.as_str())
                        });
                        TableRow {
                            id: order.id.clone(),
                            cells: vec![
                                Cell::Link(order.id.clone()),
                                Cell::text(field(Some(order), "work_order")),
                                Cell::text(field(Some(order), "product")),
                                Cell::text(field(Some(order), "mix")),
                                Cell::text(field(Some(order), "line")),
                                Cell::text(field(Some(order), "planned_start")),
                                Cell::text(field(Some(order), "planned_end")),
                                Cell::text(last.map_or_else(
                                    || "-".to_owned(),
                                    |shift| {
                                        format!(
                                            "{} shift {}: {}",
                                            field(Some(shift), "date"),
                                            field(Some(shift), "shift"),
                                            reason_words(&field(Some(shift), "outcome"))
                                        )
                                    },
                                )),
                                status_cell(&field(Some(order), "status")),
                            ],
                        }
                    })
                    .collect(),
            ));
        }
        if !all.shifts.is_empty() {
            page.tables.push(table(
                "Shift reports",
                &["ID", "Date", "Shift", "Order", "Outcome", "Pieces", "Note"],
                all.shifts
                    .iter()
                    .map(|shift| TableRow {
                        id: shift.id.clone(),
                        cells: vec![
                            Cell::Link(shift.id.clone()),
                            Cell::text(field(Some(shift), "date")),
                            Cell::text(field(Some(shift), "shift")),
                            Cell::text(
                                shift
                                    .text("order")
                                    .and_then(|id| {
                                        all.orders.iter().find(|order| order.id == id).map(
                                            |order| {
                                                format!(
                                                    "{} {}",
                                                    field(Some(order), "work_order"),
                                                    field(Some(order), "title")
                                                )
                                            },
                                        )
                                    })
                                    .unwrap_or_default(),
                            ),
                            Cell::Pill(
                                reason_words(&field(Some(shift), "outcome")),
                                match field(Some(shift), "outcome").as_str() {
                                    "realised" => Tone::Green,
                                    "partial" | "continues" => Tone::Orange,
                                    _ => Tone::Red,
                                },
                            ),
                            Cell::text(
                                shift
                                    .number("quantity")
                                    .map_or_else(|| "-".to_owned(), count),
                            ),
                            Cell::text(field(Some(shift), "note")),
                        ],
                    })
                    .collect(),
            ));
        }
        if !all.scrap.is_empty() {
            let by_reason = totals_by(&all.scrap, "reason", "quantity");
            page.tables.push(table(
                "Scrap by reason",
                &[
                    "Reason",
                    "Pieces",
                    "Share",
                    "Cumulative (Pareto)",
                    "Reports",
                ],
                {
                    // Largest first, so the cumulative share shows the few reasons that make most of the scrap.
                    let mut running = 0.0;
                    by_reason
                        .iter()
                        .map(|(reason, pieces, reports)| {
                            running += pieces;
                            TableRow {
                                id: reason.clone(),
                                cells: vec![
                                    Cell::text(reason_words(reason)),
                                    Cell::text(count(*pieces)),
                                    Cell::text(progress(*pieces, scrap)),
                                    Cell::text(progress(running, scrap)),
                                    Cell::text(reports.to_string()),
                                ],
                            }
                        })
                        .collect()
                },
            ));
            let heavy = all
                .orders
                .iter()
                .filter_map(|order| {
                    let (made, lost) =
                        (order.number("done").unwrap_or(0.0), all.scrap_of(&order.id));
                    (lost > 0.0 && lost / (made + lost) > 0.05).then(|| {
                        format!(
                            "{} {}: {} scrapped against {} done ({})",
                            order.id,
                            field(Some(order), "title"),
                            count(lost),
                            count(made),
                            percent(lost, made + lost)
                        )
                    })
                })
                .collect::<Vec<_>>();
            if !heavy.is_empty() {
                page.findings.push(Finding {
                    title: "orders with more than 5 percent scrap".to_owned(),
                    items: heavy,
                });
            }
            let process = all
                .scrap
                .iter()
                .filter(|record| record.text("reason").as_deref() == Some("process"))
                .map(|record| record.number("quantity").unwrap_or(0.0))
                .sum::<f64>();
            if process > 0.0 {
                page.findings.push(Finding {
                    title: "scrap caused by the process".to_owned(),
                    items: vec![format!(
                        "{} pieces: look for the cause in the PFMEA, or open an 8D",
                        count(process)
                    )],
                });
            }
        }
        let conflicts = all.conflicts();
        if !conflicts.is_empty() {
            page.findings.push(Finding {
                title: "work that cannot run where it is planned".to_owned(),
                items: conflicts,
            });
        }
        Ok(page)
    }

    pub(super) fn page_maintenance(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let all = self.read_operations()?;
        if let Some(id) = select {
            // A machine of the reliability table can be picked as well.
            if !all.maintenance.iter().any(|record| record.id == id) && all.machine_of(id).is_none()
            {
                return Err(format!("{id} is not a maintenance record"));
            }
        }
        let with = |status: &[&str]| {
            all.maintenance
                .iter()
                .filter(|record| status.contains(&field(Some(record), "status").as_str()))
                .count()
        };
        let corrective_open = all
            .maintenance
            .iter()
            .filter(|record| {
                record.text("kind").as_deref() == Some("corrective")
                    && matches!(
                        record.text("status").as_deref(),
                        Some("planned" | "in_progress")
                    )
            })
            .count();
        let everything = all.maintenance.iter().collect::<Vec<_>>();
        let mut page = Page {
            id: "maintenance".to_owned(),
            title: "Maintenance".to_owned(),
            description: "Maintenance of the machines, in the order it is planned.".to_owned(),
            actions: vec![
                action("Operations", "page operations"),
                action("Production", "page production"),
                action("New maintenance", "add-maintenance"),
                action("Maintenance status", "set-maintenance-status"),
            ],
            kpis: vec![
                kpi("Planned", with(&["planned"]), "not started", Tone::Blue),
                kpi(
                    "In progress",
                    with(&["in_progress"]),
                    "machines stopped",
                    Tone::Orange,
                ),
                kpi("Completed", with(&["completed"]), "done", Tone::Green),
                kpi(
                    "Corrective open",
                    corrective_open,
                    "after a failure",
                    if corrective_open > 0 {
                        Tone::Red
                    } else {
                        Tone::Green
                    },
                ),
            ],
            charts: Vec::new(),
            tables: vec![table(
                "Maintenance",
                &["ID", "Task", "Machine", "Kind", "Planned", "Status"],
                self.maintenance_rows(&all, &everything),
            )],
            detail: None,
            findings: Vec::new(),
        };
        if all.maintenance.is_empty() {
            page.findings.push(Finding {
                title: "no maintenance yet: use New maintenance, or add-maintenance".to_owned(),
                items: Vec::new(),
            });
        }
        let conflicts = all.conflicts();
        if !conflicts.is_empty() {
            page.findings.push(Finding {
                title: "work that cannot run where it is planned".to_owned(),
                items: conflicts,
            });
        }
        if !all.maintenance.is_empty() {
            page.actions.push(action(
                crate::registers_model::CORRECT_LABEL,
                "set-record maintenance",
            ));
        }
        self.reliability(&mut page)?;
        Ok(page)
    }

    pub(super) fn page_operations(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let all = self.read_operations()?;
        let chosen = match select {
            None => None,
            Some(id) => Some(all.machine_of(id).ok_or_else(|| {
                format!("{id} is not a machine or other equipment of the register")
            })?),
        };
        let machine_rows = all
            .machines
            .iter()
            .map(|machine| TableRow {
                id: machine.row.id.clone(),
                cells: vec![
                    Cell::Link(machine.row.id.clone()),
                    Cell::text(machine.label()),
                    Cell::text(field(Some(&machine.row), "asset_class").replace('_', " ")),
                    Cell::text(field(Some(&machine.row), "status").replace('_', " ")),
                    {
                        let now = machine.now();
                        let tone = if machine.in_maintenance() {
                            Tone::Orange
                        } else if machine.out_of_service() {
                            Tone::Red
                        } else if machine.running.is_empty() {
                            Tone::Blue
                        } else {
                            Tone::Green
                        };
                        Cell::Pill(now, tone)
                    },
                    Cell::text(machine.open_orders.len().to_string()),
                    Cell::text(machine.next_maintenance()),
                ],
            })
            .collect::<Vec<_>>();
        let running = all
            .orders
            .iter()
            .filter(|order| order.text("status").as_deref() == Some("in_progress"))
            .collect::<Vec<_>>();
        let (done, quantity) = running.iter().fold((0.0, 0.0), |(done, quantity), order| {
            (
                done + order.number("done").unwrap_or(0.0),
                quantity + order.number("quantity").unwrap_or(0.0),
            )
        });
        let in_maintenance = all
            .machines
            .iter()
            .filter(|machine| machine.in_maintenance())
            .count();
        let planned_maintenance = all
            .maintenance
            .iter()
            .filter(|record| record.text("status").as_deref() == Some("planned"))
            .count();
        let downtime_minutes = all
            .downtime
            .iter()
            .map(|record| record.number("minutes").unwrap_or(0.0))
            .sum::<f64>();
        let mut page = Page {
            id: "operations".to_owned(),
            title: "Operations".to_owned(),
            description: "The machines, what each is doing now, and the work planned on them."
                .to_owned(),
            actions: vec![
                action("Production", "page production"),
                action("Maintenance", "page maintenance"),
                action("New machine", "add-equipment"),
                action("New order", "add-production-order"),
                action("New maintenance", "add-maintenance"),
                action("Report downtime", "report-downtime"),
            ],
            kpis: vec![
                kpi(
                    "Machines",
                    all.machines.len(),
                    "in the register",
                    Tone::Blue,
                ),
                kpi("Orders running", running.len(), "in progress", Tone::Orange),
                kpi(
                    "Running orders done",
                    progress(done, quantity)
                        .split_whitespace()
                        .last()
                        .unwrap_or("0%"),
                    "of their pieces",
                    Tone::Blue,
                ),
                kpi(
                    "In maintenance",
                    in_maintenance,
                    "machines stopped",
                    if in_maintenance > 0 {
                        Tone::Orange
                    } else {
                        Tone::Green
                    },
                ),
                kpi(
                    "Maintenance planned",
                    planned_maintenance,
                    "not started",
                    Tone::Blue,
                ),
                kpi(
                    "Downtime",
                    count(downtime_minutes),
                    "minutes reported",
                    if downtime_minutes > 0.0 {
                        Tone::Orange
                    } else {
                        Tone::Green
                    },
                ),
            ],
            charts: Vec::new(),
            tables: vec![table(
                "Machines and equipment",
                &[
                    "ID",
                    "Machine",
                    "Class",
                    "Register status",
                    "Now",
                    "Open orders",
                    "Next maintenance",
                ],
                machine_rows,
            )],
            detail: None,
            findings: Vec::new(),
        };
        if all.machines.is_empty() {
            page.findings.push(Finding {
                title: "no machine registered: register-asset --asset-class=machine ...".to_owned(),
                items: Vec::new(),
            });
        }
        if !all.downtime.is_empty() {
            page.tables.push(table(
                "Downtime by reason",
                &["Reason", "Minutes", "Share", "Reports"],
                totals_by(&all.downtime, "reason", "minutes")
                    .iter()
                    .map(|(reason, minutes, reports)| TableRow {
                        id: reason.clone(),
                        cells: vec![
                            Cell::text(reason_words(reason)),
                            Cell::text(count(*minutes)),
                            Cell::text(progress(*minutes, downtime_minutes)),
                            Cell::text(reports.to_string()),
                        ],
                    })
                    .collect(),
            ));
            page.tables.push(table(
                "Downtime by machine",
                &["Machine", "Minutes", "Reports", "Mostly"],
                totals_by(&all.downtime, "machine", "minutes")
                    .iter()
                    .map(|(machine, minutes, reports)| {
                        let own = all
                            .downtime
                            .iter()
                            .filter(|record| {
                                record.text("machine").as_deref() == Some(machine.as_str())
                            })
                            .cloned()
                            .collect::<Vec<_>>();
                        let mostly = totals_by(&own, "reason", "minutes")
                            .first()
                            .map_or_else(String::new, |(reason, _, _)| reason_words(reason));
                        TableRow {
                            id: machine.clone(),
                            cells: vec![
                                Cell::Link(machine.clone()),
                                Cell::text(count(*minutes)),
                                Cell::text(reports.to_string()),
                                Cell::text(mostly),
                            ],
                        }
                    })
                    .collect(),
            ));
        }
        let unrepaired = all.unrepaired();
        if !unrepaired.is_empty() {
            page.findings.push(Finding {
                title: "breakdowns without a repair on record".to_owned(),
                items: unrepaired,
            });
        }
        if let Some(machine) = chosen {
            let stops = all
                .downtime
                .iter()
                .filter(|record| record.text("machine").as_deref() == Some(machine.row.id.as_str()))
                .map(|record| TableRow {
                    id: record.id.clone(),
                    cells: vec![
                        Cell::Link(record.id.clone()),
                        Cell::text(count(record.number("minutes").unwrap_or(0.0))),
                        Cell::text(reason_words(&field(Some(record), "reason"))),
                        Cell::text(record.text("order").unwrap_or_else(|| "-".to_owned())),
                        Cell::text(field(Some(record), "note")),
                    ],
                })
                .collect::<Vec<_>>();
            if !stops.is_empty() {
                page.actions.push(action(
                    crate::registers_model::CORRECT_LABEL,
                    "set-record downtime",
                ));
            }
            page.tables.push(table(
                &format!("Downtime of {}", machine.label()),
                &["ID", "Minutes", "Reason", "Order", "Note"],
                stops,
            ));
            let orders = machine.open_orders.iter().collect::<Vec<_>>();
            page.tables.push(table(
                &format!("Open orders on {}", machine.label()),
                &[
                    "ID", "Order", "Product", "Machine", "Done", "Scrap", "Progress", "Status",
                    "Due",
                ],
                self.order_rows(&all, &orders),
            ));
            let records = machine.maintenance.iter().collect::<Vec<_>>();
            page.tables.push(table(
                &format!("Maintenance of {}", machine.label()),
                &["ID", "Task", "Machine", "Kind", "Planned", "Status"],
                self.maintenance_rows(&all, &records),
            ));
        }
        let conflicts = all.conflicts();
        if !conflicts.is_empty() {
            page.findings.push(Finding {
                title: "work that cannot run where it is planned".to_owned(),
                items: conflicts,
            });
        }
        Ok(page)
    }
}
