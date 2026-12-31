//! The page `oee`: its register (shift length, breaks and ideal cycle time of each machine) and
//! what the shift reports, downtime and scrap of the shop floor make of them, day by day.
//! Nothing is stored; a day whose figures are not all there is shown and not added up.

use std::collections::BTreeSet;

use super::super::*;
use super::field;
use super::operations::table;
use crate::oee_model::Time;
use crate::operations_model::{DOWNTIME_TYPE, PRODUCTION_ORDER_TYPE, SCRAP_TYPE, SHIFT_TYPE};
use crate::view_model::{Cell, Finding, Page, TableRow};

fn folded(name: &str) -> String {
    name.trim().to_lowercase()
}

fn percent(value: Option<f64>) -> Cell {
    Cell::text(value.map_or_else(String::new, |value| format!("{:.1}%", value * 100.0)))
}

fn whole(value: f64) -> Cell {
    Cell::text(format!("{value:.0}"))
}

/// What the records of the shop floor say.
struct Floor {
    orders: Vec<Row>,
    shifts: Vec<Row>,
    stops: Vec<Row>,
    scrap: Vec<Row>,
}

/// What is entered for one machine.
struct Standards<'a>(Vec<&'a Row>);

impl<'a> Standards<'a> {
    /// The row that gives the shift length: one for every product before one for a product.
    fn shift(&self) -> Option<&'a Row> {
        let gives = |row: &&&Row| row.number("shift_minutes").is_some_and(|value| value > 0.0);
        self.0
            .iter()
            .filter(gives)
            .find(|row| field(Some(row), "product").trim().is_empty())
            .or_else(|| self.0.iter().find(gives))
            .copied()
    }

    /// The ideal cycle time of a product in seconds: its own, else the one of every product.
    fn cycle(&self, product: &str) -> Option<f64> {
        let of = |wanted: &str| {
            self.0
                .iter()
                .filter(|row| folded(&field(Some(row), "product")) == wanted)
                .filter_map(|row| row.number("cycle_seconds"))
                .find(|seconds| *seconds > 0.0)
        };
        of(&folded(product)).or_else(|| of(""))
    }
}

/// One day of one machine.
struct Day {
    date: String,
    shifts: usize,
    planned: f64,
    stopped: f64,
    pieces: Option<f64>,
    scrapped: f64,
    time: Option<Time>,
    /// Why not every figure is there.
    note: String,
}

impl Floor {
    fn order(&self, id: &str) -> Option<&Row> {
        self.orders.iter().find(|row| row.id == id)
    }

    fn on_machine(&self, order: &str, machine: &str) -> bool {
        self.order(order)
            .is_some_and(|row| field(Some(row), "machine") == machine)
    }

    fn day(&self, machine: &str, date: &str, standards: &Standards<'_>) -> Day {
        let of_day = |row: &&Row| field(Some(row), "date") == date;
        let reports: Vec<&Row> = self
            .shifts
            .iter()
            .filter(of_day)
            .filter(|row| self.on_machine(&field(Some(row), "order"), machine))
            .collect();
        let shifts = reports
            .iter()
            .map(|row| folded(&field(Some(row), "shift")))
            .collect::<BTreeSet<_>>()
            .len();
        let minutes = |planned: bool| -> f64 {
            self.stops
                .iter()
                .filter(of_day)
                .filter(|row| field(Some(row), "machine") == machine)
                .filter(|row| (field(Some(row), "reason") == "planned_stop") == planned)
                .filter_map(|row| row.number("minutes"))
                .sum()
        };
        let stopped = minutes(false);
        let scrap: Vec<&Row> = self
            .scrap
            .iter()
            .filter(of_day)
            .filter(|row| self.on_machine(&field(Some(row), "order"), machine))
            .collect();
        let scrapped = scrap.iter().filter_map(|row| row.number("quantity")).sum();

        // The pieces and the minutes they take at the ideal cycle time.
        let mut notes: Vec<String> = Vec::new();
        let cycle_of = |order: &str, notes: &mut Vec<String>| {
            let product = self
                .order(order)
                .map(|row| field(Some(row), "product"))
                .unwrap_or_default();
            let cycle = standards.cycle(&product);
            if cycle.is_none() {
                notes.push(format!("no cycle time for {product}"));
            }
            cycle
        };
        let (mut pieces, mut made, mut lost) = (0.0, 0.0, 0.0);
        let mut counted = true;
        for report in &reports {
            let quantity = match report.number("quantity") {
                Some(quantity) => quantity,
                None if field(Some(report), "outcome") == "not_realised" => 0.0,
                None => {
                    notes.push("a shift report gives no pieces".to_owned());
                    counted = false;
                    continue;
                }
            };
            pieces += quantity;
            if quantity > 0.0 {
                match cycle_of(&field(Some(report), "order"), &mut notes) {
                    Some(cycle) => made += quantity * cycle / 60.0,
                    None => counted = false,
                }
            }
        }
        for report in &scrap {
            match cycle_of(&field(Some(report), "order"), &mut notes) {
                Some(cycle) => lost += report.number("quantity").unwrap_or(0.0) * cycle / 60.0,
                None => counted = false,
            }
        }
        if counted && scrapped > pieces {
            notes.push("more pieces scrapped than made".to_owned());
            counted = false;
        }

        let planned = standards.shift().map(|row| {
            let length = row.number("shift_minutes").unwrap_or(0.0);
            let breaks = row.number("break_minutes").unwrap_or(0.0);
            shifts as f64 * (length - breaks) - minutes(true)
        });
        match planned {
            None => notes.push("no shift length is entered".to_owned()),
            Some(planned) if planned <= 0.0 => {
                notes.push("breaks and planned stops fill the shifts".to_owned());
            }
            Some(planned) if stopped > planned => {
                notes.push("stopped longer than the planned time".to_owned());
            }
            Some(_) => {}
        }
        let time = planned
            .filter(|planned| *planned > 0.0 && stopped <= *planned && counted)
            .map(|planned| Time {
                planned,
                run: planned - stopped,
                made,
                good: made - lost,
            });
        notes.sort();
        notes.dedup();
        Day {
            date: date.to_owned(),
            shifts,
            planned: planned.unwrap_or(0.0).max(0.0),
            stopped,
            pieces: counted.then_some(pieces),
            scrapped,
            time,
            note: notes.join("; "),
        }
    }
}

impl DemoApp {
    pub(super) fn page_oee(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let entered = rows(&self.query_quality("registry.oee_standard", None, None)?);
        // A row of the computed tables may stand for a machine nothing is entered for.
        let select = select.filter(|id| entered.iter().any(|row| row.id == *id));
        let mut page = self.page_register("oee", select)?;
        let floor = Floor {
            orders: rows(&self.query_quality(PRODUCTION_ORDER_TYPE, None, None)?),
            shifts: rows(&self.query_quality(SHIFT_TYPE, None, None)?),
            stops: rows(&self.query_quality(DOWNTIME_TYPE, None, None)?),
            scrap: rows(&self.query_quality(SCRAP_TYPE, None, None)?),
        };
        let mut machines: Vec<(String, String)> = rows(&self.query_assets_where(None)?)
            .into_iter()
            .map(|asset| {
                let name = field(Some(&asset), "identity_label");
                (asset.id, name)
            })
            .collect();
        machines.sort_by_key(|machine| folded(&machine.1));

        let (mut machine_rows, mut day_rows, mut lost_rows) = (Vec::new(), Vec::new(), Vec::new());
        let (mut fast, mut unreported) = (Vec::new(), Vec::new());
        for (id, name) in &machines {
            let standards = Standards(
                entered
                    .iter()
                    .filter(|row| {
                        let said = field(Some(row), "name");
                        said.trim() == id || folded(&said) == folded(name)
                    })
                    .collect(),
            );
            let row_id = standards
                .0
                .first()
                .map_or_else(|| id.clone(), |row| row.id.clone());
            let reported: BTreeSet<String> = floor
                .shifts
                .iter()
                .filter(|row| floor.on_machine(&field(Some(row), "order"), id))
                .map(|row| field(Some(row), "date"))
                .collect();
            let silent: BTreeSet<String> = floor
                .stops
                .iter()
                .filter(|row| field(Some(row), "machine") == *id)
                .chain(
                    floor
                        .scrap
                        .iter()
                        .filter(|row| floor.on_machine(&field(Some(row), "order"), id)),
                )
                .map(|row| field(Some(row), "date"))
                .filter(|date| !date.is_empty() && !reported.contains(date))
                .collect();
            unreported.extend(silent.iter().map(|date| format!("{name}, {date}")));
            if reported.is_empty() {
                continue;
            }
            let days: Vec<Day> = reported
                .iter()
                .map(|date| floor.day(id, date, &standards))
                .collect();
            let mut all = Time::default();
            let mut complete = BTreeSet::new();
            for day in &days {
                if let Some(time) = &day.time {
                    all.add(time);
                    complete.insert(day.date.as_str());
                    if time.performance().is_some_and(|value| value > 1.0) {
                        fast.push(format!("{name}, {}", day.date));
                    }
                }
            }
            machine_rows.push(TableRow {
                id: row_id.clone(),
                cells: vec![
                    Cell::text(name),
                    Cell::text(format!("{} of {}", complete.len(), days.len())),
                    percent(all.availability()),
                    percent(all.performance()),
                    percent(all.quality()),
                    percent(all.oee()),
                ],
            });
            for day in days.iter().rev() {
                let of =
                    |figure: fn(&Time) -> Option<f64>| percent(day.time.as_ref().and_then(figure));
                day_rows.push(TableRow {
                    id: row_id.clone(),
                    cells: vec![
                        Cell::text(name),
                        Cell::text(&day.date),
                        Cell::text(day.shifts.to_string()),
                        whole(day.planned),
                        whole(day.stopped),
                        Cell::text(day.pieces.map_or_else(String::new, |n| format!("{n:.0}"))),
                        whole(day.scrapped),
                        of(Time::availability),
                        of(Time::performance),
                        of(Time::quality),
                        of(Time::oee),
                        Cell::text(&day.note),
                    ],
                });
            }
            if complete.is_empty() {
                continue;
            }
            let mut reasons: BTreeMap<String, f64> = BTreeMap::new();
            for stop in &floor.stops {
                let reason = field(Some(stop), "reason");
                if field(Some(stop), "machine") == *id
                    && reason != "planned_stop"
                    && complete.contains(field(Some(stop), "date").as_str())
                {
                    *reasons
                        .entry(format!("stopped: {}", reason.replace('_', " ")))
                        .or_default() += stop.number("minutes").unwrap_or(0.0);
                }
            }
            reasons.insert("slower than the ideal cycle".to_owned(), all.run - all.made);
            reasons.insert("scrapped pieces".to_owned(), all.made - all.good);
            let mut reasons: Vec<(String, f64)> = reasons
                .into_iter()
                .filter(|(_, minutes)| *minutes >= 0.5)
                .collect();
            reasons.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (reason, minutes) in reasons {
                lost_rows.push(TableRow {
                    id: row_id.clone(),
                    cells: vec![
                        Cell::text(name),
                        Cell::text(reason),
                        whole(minutes),
                        percent((all.planned > 0.0).then(|| minutes / all.planned)),
                    ],
                });
            }
        }

        if !machine_rows.is_empty() {
            page.tables.push(table(
                "Each machine",
                &[
                    "Machine",
                    "Days counted",
                    "Availability",
                    "Performance",
                    "Quality",
                    "OEE",
                ],
                machine_rows,
            ));
        }
        if !lost_rows.is_empty() {
            page.tables.push(table(
                "Where the planned time went",
                &["Machine", "Lost to", "Minutes", "Of planned"],
                lost_rows,
            ));
        }
        if !day_rows.is_empty() {
            page.tables.push(table(
                "Day by day",
                &[
                    "Machine",
                    "Day",
                    "Shifts",
                    "Planned min",
                    "Stopped min",
                    "Made",
                    "Scrapped",
                    "Availability",
                    "Performance",
                    "Quality",
                    "OEE",
                    "Note",
                ],
                day_rows,
            ));
        }
        let mut left_out = Vec::new();
        let undated = |rows: &[Row]| {
            rows.iter()
                .filter(|row| field(Some(row), "date").is_empty())
                .count()
        };
        for (count, what) in [
            (undated(&floor.stops), "stops without a date"),
            (undated(&floor.scrap), "scrap reports without a date"),
            (
                floor
                    .shifts
                    .iter()
                    .filter(|row| {
                        floor
                            .order(&field(Some(row), "order"))
                            .is_some_and(|order| field(Some(order), "machine").is_empty())
                    })
                    .count(),
                "shift reports on orders without a machine",
            ),
        ] {
            if count > 0 {
                left_out.push(format!("{what}: {count}"));
            }
        }
        if !unreported.is_empty() {
            left_out.push(format!(
                "days with stops or scrap and no shift report: {}",
                unreported.join("; ")
            ));
        }
        if !left_out.is_empty() {
            page.findings.push(Finding {
                title: "Not counted".to_owned(),
                items: left_out,
            });
        }
        if !fast.is_empty() {
            page.findings.push(Finding {
                title: "Faster than the ideal cycle: check the cycle time or the count".to_owned(),
                items: fast,
            });
        }
        page.findings.push(Finding {
            title: "How it is read".to_owned(),
            items: vec![
                "Planned time: the shifts reported on the machine that day, each the shift length less the breaks, less the planned stops (preventive maintenance is reported as a planned stop).".to_owned(),
                "Availability: planned time less the other stops, of the planned time. Performance: pieces made at the ideal cycle time, of the running time. Quality: pieces not scrapped, of pieces made. OEE: the three multiplied.".to_owned(),
                "The pieces of a shift report are all pieces made, scrapped ones included. A machine adds up only the days that have every figure.".to_owned(),
            ],
        });
        Ok(page)
    }
}
