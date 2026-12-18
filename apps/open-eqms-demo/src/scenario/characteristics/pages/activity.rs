//! The Activity Graph: what happened on the line, event by event, with how much was made and
//! scrapped at each, after the owner's graph of traceability of activities and events in
//! production related to claims. What the events say together (what stands out, which kinds of
//! activity go with scrap, where the share of scrap is going) is worked out from the events when
//! the page is shown (`activity_model`); nothing of it is stored.

use super::super::*;
use super::field;
use crate::activity_model::{analyse, kind_name, Direction, Event, STAND_OUT_FACTOR};
use crate::operations_model::PRODUCTION_ORDER_TYPE;
use crate::view_model::{
    Cell, Chart, ChartLine, ChartSeries, Finding, Kpi, Page, PageAction, Table, TableRow, Tone,
};

fn kpi(label: &str, value: impl ToString, foot: &str, tone: Tone) -> Kpi {
    Kpi {
        label: label.to_owned(),
        value: value.to_string(),
        foot: foot.to_owned(),
        tone,
    }
}

fn action(label: &str, command: &str) -> PageAction {
    PageAction {
        label: label.to_owned(),
        command: command.to_owned(),
    }
}

fn percent(share: f64) -> String {
    format!("{:.1}%", share * 100.0)
}

fn quantity(value: f64) -> String {
    if (value - value.round()).abs() < 0.05 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}

/// The month and day of a date, for the bottom of a chart.
fn short(date: &str) -> String {
    date.get(5..).unwrap_or(date).to_owned()
}

/// Which activities a page shows.
enum Scope {
    Everything,
    Claim(String),
    Order(String),
    Machine(String),
}

impl DemoApp {
    pub(super) fn page_activity(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let all = self.read_activities()?;
        let scope = match select {
            None => Scope::Everything,
            Some(id) if all.iter().any(|row| row.id == id) => Scope::Everything,
            Some(id) if self.read_claims()?.iter().any(|view| view.claim.id == id) => {
                Scope::Claim(id.to_owned())
            }
            Some(id) if self.fetch_quality(PRODUCTION_ORDER_TYPE, id).is_ok() => {
                Scope::Order(id.to_owned())
            }
            Some(id) if self.check_machine(id).is_ok() => Scope::Machine(id.to_owned()),
            Some(id) => {
                return Err(format!(
                    "{id} is not an activity, a claim, a production order or a machine"
                ))
            }
        };
        let (title, kept): (String, Vec<Row>) = match &scope {
            Scope::Everything => ("Activities".to_owned(), all),
            Scope::Claim(id) => (
                format!("Activities traced to {id}"),
                all.into_iter()
                    .filter(|row| row.text("claim").as_deref() == Some(id.as_str()))
                    .collect(),
            ),
            Scope::Order(id) => (
                format!("Activities of {id}"),
                all.into_iter()
                    .filter(|row| row.text("order").as_deref() == Some(id.as_str()))
                    .collect(),
            ),
            Scope::Machine(id) => (
                format!("Activities on {id}"),
                all.into_iter()
                    .filter(|row| row.text("machine").as_deref() == Some(id.as_str()))
                    .collect(),
            ),
        };
        let events = kept
            .iter()
            .map(|row| Event {
                kind: field(Some(row), "kind"),
                produced: row.number("produced").unwrap_or(0.0),
                scrap: row.number("scrap").unwrap_or(0.0),
            })
            .collect::<Vec<_>>();
        let found = analyse(&events);
        let overall = found.share;

        let mut running = 0.0;
        let table_rows = kept
            .iter()
            .zip(&events)
            .enumerate()
            .map(|(index, (row, event))| {
                running += event.produced;
                TableRow {
                    id: row.id.clone(),
                    cells: vec![
                        Cell::Link(row.id.clone()),
                        Cell::text(field(Some(row), "date")),
                        Cell::text(field(Some(row), "title")),
                        Cell::text(kind_name(&event.kind)),
                        Cell::text(quantity(event.produced)),
                        Cell::text(quantity(event.scrap)),
                        match event.share() {
                            Some(share) if found.stand_out.contains(&index) => {
                                Cell::Pill(percent(share), Tone::Red)
                            }
                            Some(share) => Cell::text(percent(share)),
                            None => Cell::text("-"),
                        },
                        Cell::text(quantity(running)),
                        Cell::text(row.text("claim").unwrap_or_else(|| "-".to_owned())),
                    ],
                }
            })
            .collect::<Vec<_>>();

        let labels = kept
            .iter()
            .map(|row| short(&field(Some(row), "date")))
            .collect::<Vec<_>>();
        let charts = if events.is_empty() {
            Vec::new()
        } else {
            vec![
                Chart {
                    forecast: Vec::new(),
                    graph: None,
                    across: Vec::new(),
                    title: "Made and scrapped at each activity".to_owned(),
                    points: Vec::new(),
                    lines: Vec::new(),
                    flagged: Vec::new(),
                    bars: vec![
                        ChartSeries {
                            label: "Made".to_owned(),
                            values: events.iter().map(|event| event.produced).collect(),
                            tone: Tone::Green,
                        },
                        ChartSeries {
                            label: "Scrap".to_owned(),
                            values: events.iter().map(|event| event.scrap).collect(),
                            tone: Tone::Red,
                        },
                    ],
                    labels: labels.clone(),
                },
                Chart {
                    forecast: Vec::new(),
                    graph: None,
                    across: Vec::new(),
                    title: "Share of scrap at each activity (%)".to_owned(),
                    points: events
                        .iter()
                        .map(|event| event.share().unwrap_or(0.0) * 100.0)
                        .collect(),
                    lines: if overall > 0.0 {
                        vec![
                            ChartLine {
                                label: "Average".to_owned(),
                                value: overall * 100.0,
                                tone: Tone::Blue,
                            },
                            ChartLine {
                                label: format!("{STAND_OUT_FACTOR:.0}x"),
                                value: overall * 100.0 * STAND_OUT_FACTOR,
                                tone: Tone::Red,
                            },
                        ]
                    } else {
                        Vec::new()
                    },
                    flagged: found.stand_out.clone(),
                    bars: Vec::new(),
                    labels,
                },
            ]
        };

        let (direction_text, direction_tone) = match found.direction {
            Some(Direction::Rising) => ("rising", Tone::Red),
            Some(Direction::Falling) => ("falling", Tone::Green),
            Some(Direction::Steady) => ("steady", Tone::Blue),
            None => ("-", Tone::Blue),
        };
        let mut page = Page {
            id: "activity".to_owned(),
            title: "Activity Graph".to_owned(),
            description: "What happened on the line, event by event: how much was made and \
                          scrapped, what stands out and where the share of scrap is going."
                .to_owned(),
            actions: vec![
                action("Production", "page production"),
                action("Claims", "page claims"),
                action("New activity", "add-activity"),
                action("Trace to claim", "trace-claim"),
                action(crate::registers_model::CORRECT_LABEL, "set-record activity"),
            ],
            kpis: vec![
                kpi("Activities", events.len(), "recorded", Tone::Blue),
                kpi("Made", quantity(found.produced), "good", Tone::Green),
                kpi(
                    "Scrap",
                    quantity(found.scrap),
                    "thrown away",
                    if found.scrap > 0.0 {
                        Tone::Orange
                    } else {
                        Tone::Green
                    },
                ),
                kpi(
                    "Scrap share",
                    percent(overall),
                    "of all that was made",
                    if found.stand_out.is_empty() {
                        Tone::Blue
                    } else {
                        Tone::Orange
                    },
                ),
                kpi(
                    "Direction",
                    direction_text,
                    "of the share, latest activities",
                    direction_tone,
                ),
            ],
            charts,
            tables: vec![Table {
                title,
                columns: [
                    "ID",
                    "Date",
                    "Activity",
                    "Kind",
                    "Made",
                    "Scrap",
                    "Scrap %",
                    "Made in all",
                    "Claim",
                ]
                .iter()
                .map(|&column| column.to_owned())
                .collect(),
                rows: table_rows,
            }],
            detail: None,
            findings: Vec::new(),
        };
        if events.is_empty() {
            page.findings.push(Finding {
                title: "no activity yet: use New activity, or add-activity".to_owned(),
                items: Vec::new(),
            });
            return Ok(page);
        }
        if !found.stand_out.is_empty() {
            page.findings.push(Finding {
                title: "activities whose scrap stands out".to_owned(),
                items: found
                    .stand_out
                    .iter()
                    .map(|&index| {
                        let (row, event) = (&kept[index], &events[index]);
                        format!(
                            "{} {}: scrap {} of {} ({}), {:.1}x the share of all",
                            field(Some(row), "date"),
                            field(Some(row), "title"),
                            quantity(event.scrap),
                            quantity(event.produced + event.scrap),
                            percent(event.share().unwrap_or(0.0)),
                            event.share().unwrap_or(0.0) / overall
                        )
                    })
                    .collect(),
            });
        }
        if !found.kinds.is_empty() {
            page.findings.push(Finding {
                title: "activity kinds that go with scrap".to_owned(),
                items: found
                    .kinds
                    .iter()
                    .map(|kind| {
                        format!(
                            "{}: {} activities, scrap {} ({:.1}x the share of all); about the same is to be expected at the next one",
                            kind_name(&kind.kind),
                            kind.events,
                            percent(kind.share),
                            kind.times
                        )
                    })
                    .collect(),
            });
        }
        if found.direction == Some(Direction::Rising) {
            let shares = events.iter().filter_map(Event::share).collect::<Vec<_>>();
            let latest = &shares[shares
                .len()
                .saturating_sub(crate::activity_model::TREND_EVENTS)..];
            page.findings.push(Finding {
                title: "the share of scrap is rising".to_owned(),
                items: vec![format!(
                    "over the last {} activities with output: {} to {}",
                    latest.len(),
                    percent(latest[0]),
                    percent(latest[latest.len() - 1])
                )],
            });
        }
        if let Scope::Claim(id) = &scope {
            let first = kept.first().map(|row| field(Some(row), "date"));
            let last = kept.last().map(|row| field(Some(row), "date"));
            page.findings.push(Finding {
                title: format!("traced to {id}"),
                items: vec![format!(
                    "{} activities from {} to {}",
                    kept.len(),
                    first.unwrap_or_default(),
                    last.unwrap_or_default()
                )],
            });
        }
        Ok(page)
    }
}
