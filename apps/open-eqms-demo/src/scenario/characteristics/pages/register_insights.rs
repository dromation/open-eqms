//! What the records of the menu registers (`registers_menu`) say: what is below or above what it
//! should be, what failed, what was passed without the check it asks for, and one chart. Nothing
//! is stored; it is read from the records every time.

use super::super::break_even::BreakEven;
use super::super::*;
use super::field;
use super::operations::table;
use crate::registers_model::{Register, RegisterKind};
use crate::view_model::{Cell, Chart, ChartSeries, Finding, Page, TableRow, Tone};

/// Statuses after which a record no longer asks for anything.
const FINISHED: &[&str] = &[
    "done",
    "completed",
    "cancelled",
    "closed",
    "rejected",
    "verified",
    "released",
    "obsolete",
    "received",
    "processed",
    "delivered",
    "stopped",
    "dropped",
    "won",
    "lost",
    "handed_over",
    "achieved",
    "not_required",
    "not_applicable",
    "compliant",
    "rolled_out",
    "executed",
    "reviewed",
    "accepted",
    "evaluated",
    "automated",
];

/// The registers of which two numbers are compared, record by record, in the chart.
/// (register, first field, its name, second field, its name)
const PAIRS: &[(&str, &str, &str, &str, &str)] = &[
    ("budget", "budgeted", "Planned", "actual", "Actual"),
    ("project-resource", "budgeted", "Planned", "used", "Used"),
    ("capacity-plan", "capacity", "Capacity", "demand", "Demand"),
    (
        "demand-forecast",
        "forecast",
        "Planned demand",
        "actual",
        "Actual demand",
    ),
    ("cost-variance", "standard", "Standard", "actual", "Actual"),
    ("storage-location", "capacity", "Capacity", "used", "Used"),
    ("investment", "amount", "Amount", "saving", "Saving a year"),
    (
        "spare-part",
        "minimum",
        "Least to keep",
        "on_hand",
        "On hand",
    ),
    (
        "standard-work",
        "takt",
        "Takt time (s)",
        "cycle",
        "Cycle time (s)",
    ),
];

/// How many records or names a chart shows; the rest stay in the table.
const PLACES: usize = 12;

pub(super) fn is_menu_register(register: &Register) -> bool {
    register.type_name.starts_with("registry.")
}

fn label(register: &Register, row: &Row) -> String {
    format!("{} {}", row.id, field(Some(row), register.primary))
}

fn find(page: &mut Page, title: &str, items: Vec<String>) {
    if !items.is_empty() {
        page.findings.push(Finding {
            title: title.to_owned(),
            items,
        });
    }
}

/// The records for which `test` holds, by their name.
fn those(register: &Register, all: &[Row], test: impl Fn(&Row) -> bool) -> Vec<String> {
    all.iter()
        .filter(|row| test(row))
        .map(|row| label(register, row))
        .collect()
}

fn above(row: &Row, higher: &str, lower: &str) -> bool {
    matches!((row.number(higher), row.number(lower)), (Some(a), Some(b)) if a > b)
}

fn findings(register: &Register, all: &[Row], page: &mut Page) {
    let said = |row: &Row, name: &str, value: &str| field(Some(row), name) == value;
    let open = |row: &Row| !FINISHED.contains(&field(Some(row), "status").as_str());
    let has = |name: &str| register.fields.iter().any(|item| item.name == name);

    if has("outcome") {
        find(
            page,
            "failed",
            those(register, all, |row| said(row, "outcome", "failed")),
        );
    }
    if has("result") {
        find(
            page,
            "not passed",
            those(register, all, |row| {
                said(row, "result", "failed") || said(row, "result", "rejected")
            }),
        );
    }
    match register.slug {
        "spare-part" => find(
            page,
            "spare parts below the least to keep",
            those(register, all, |row| above(row, "minimum", "on_hand")),
        ),
        "storage-location" => find(
            page,
            "locations holding more than they can",
            those(register, all, |row| above(row, "used", "capacity")),
        ),
        "capacity-plan" => find(
            page,
            "demand above the capacity",
            those(register, all, |row| above(row, "demand", "capacity")),
        ),
        "project-resource" => find(
            page,
            "resources used beyond the plan",
            those(register, all, |row| above(row, "used", "budgeted")),
        ),
        "budget" => find(
            page,
            "budget lines spent over the plan",
            those(register, all, |row| above(row, "actual", "budgeted")),
        ),
        "cost-variance" => find(
            page,
            "spending above the standard",
            those(register, all, |row| {
                open(row) && above(row, "actual", "standard")
            }),
        ),
        "cost-model" => find(
            page,
            "products priced below their cost",
            those(register, all, |row| {
                let cost: f64 = ["material", "labour", "machine", "overhead"]
                    .iter()
                    .filter_map(|name| row.number(name))
                    .sum();
                row.number("price").is_some_and(|price| price < cost)
            }),
        ),
        "transport-condition" => find(
            page,
            "readings outside the allowed range",
            those(register, all, |row| {
                above(row, "measured", "upper") || above(row, "lower", "measured")
            }),
        ),
        "sourcing" => find(
            page,
            "materials with only one source",
            those(register, all, |row| said(row, "single_source", "yes")),
        ),
        "supplier" => {
            find(
                page,
                "suppliers rated C or blocked",
                those(register, all, |row| {
                    said(row, "rating", "c") || said(row, "status", "blocked")
                }),
            );
            find(
                page,
                "suppliers with late deliveries",
                those(register, all, |row| {
                    row.number("late").is_some_and(|late| late > 0.0)
                }),
            );
        }
        "nonconformity" => find(
            page,
            "nonconformities with no disposition decided",
            those(register, all, |row| {
                open(row) && said(row, "disposition", "undecided")
            }),
        ),
        "capa" => {
            find(
                page,
                "actions that did not work",
                those(register, all, |row| {
                    said(row, "effectiveness", "not_effective")
                }),
            );
            find(
                page,
                "closed without checking the effectiveness",
                those(register, all, |row| {
                    said(row, "status", "closed") && said(row, "effectiveness", "not_checked")
                }),
            );
        }
        "audit" => find(
            page,
            "audits with major findings not closed",
            those(register, all, |row| {
                open(row) && row.number("majors").is_some_and(|majors| majors > 0.0)
            }),
        ),
        "raid-item" => find(
            page,
            "high risks and issues still open",
            those(register, all, |row| {
                open(row) && said(row, "severity", "high")
            }),
        ),
        "safety-event" => find(
            page,
            "severe safety events not closed",
            those(register, all, |row| {
                open(row) && said(row, "severity", "high")
            }),
        ),
        "environmental-aspect" => find(
            page,
            "significant aspects with no objective",
            those(register, all, |row| {
                said(row, "significance", "high") && field(Some(row), "objective").is_empty()
            }),
        ),
        "compliance-requirement" => {
            find(
                page,
                "requirements not met",
                those(register, all, |row| said(row, "status", "gap")),
            );
            find(
                page,
                "marked compliant with no evidence named",
                those(register, all, |row| {
                    said(row, "status", "compliant") && field(Some(row), "evidence").is_empty()
                }),
            );
        }
        "engineering-change" => find(
            page,
            "implemented while the customer's approval is still needed",
            those(register, all, |row| {
                said(row, "customer_approval", "needed")
                    && (said(row, "status", "implemented") || said(row, "status", "verified"))
            }),
        ),
        "training-need" => find(
            page,
            "training that was not effective",
            those(register, all, |row| {
                said(row, "effectiveness", "not_effective")
            }),
        ),
        "sensor" => find(
            page,
            "faulty sensors",
            those(register, all, |row| said(row, "status", "faulty")),
        ),
        "signal" => find(
            page,
            "signals that cannot be trusted",
            those(register, all, |row| said(row, "quality", "bad")),
        ),
        "ai-data-set" => find(
            page,
            "data authorized with nobody named who authorized it",
            those(register, all, |row| {
                said(row, "status", "authorized") && field(Some(row), "authorized_by").is_empty()
            }),
        ),
        "ai-proposal" => find(
            page,
            "proposals decided with nobody named who decided",
            those(register, all, |row| {
                !said(row, "status", "proposed") && field(Some(row), "decided_by").is_empty()
            }),
        ),
        "ai-draft" => find(
            page,
            "drafts accepted with nobody named who reviewed them",
            those(register, all, |row| {
                said(row, "status", "accepted") && field(Some(row), "reviewed_by").is_empty()
            }),
        ),
        _ => {}
    }
}

fn bars(title: String, labels: Vec<String>, series: Vec<ChartSeries>) -> Chart {
    Chart {
        title,
        points: Vec::new(),
        lines: Vec::new(),
        flagged: Vec::new(),
        bars: series,
        labels,
        forecast: Vec::new(),
        graph: None,
        across: Vec::new(),
    }
}

fn series(label: &str, values: Vec<f64>, tone: Tone) -> ChartSeries {
    ChartSeries {
        label: label.to_owned(),
        values,
        tone,
    }
}

/// One value for each name, in the order of `names`, at most `PLACES` of them.
fn counted(title: String, names: Vec<(String, f64)>, label: &str) -> Option<Chart> {
    let mut sums: Vec<(String, f64)> = Vec::new();
    for (name, value) in names {
        match sums.iter_mut().find(|(known, _)| *known == name) {
            Some((_, sum)) => *sum += value,
            None => sums.push((name, value)),
        }
    }
    sums.truncate(PLACES);
    // One bar alone says nothing the count above does not.
    (sums.len() > 1).then(|| {
        let (labels, values): (Vec<_>, Vec<_>) = sums.into_iter().unzip();
        bars(title, labels, vec![series(label, values, Tone::Blue)])
    })
}

/// The chart of a register: two numbers side by side, an amount by category, or how many records
/// there are of each status (or kind).
fn chart(register: &Register, all: &[Row]) -> Option<Chart> {
    let name = |row: &Row| field(Some(row), register.primary);
    if let Some((_, first, first_name, second, second_name)) =
        PAIRS.iter().find(|(slug, ..)| *slug == register.slug)
    {
        let rows = all
            .iter()
            .filter(|row| row.number(first).is_some() || row.number(second).is_some())
            .take(PLACES)
            .collect::<Vec<_>>();
        if !rows.is_empty() {
            let values = |field: &str| {
                rows.iter()
                    .map(|row| row.number(field).unwrap_or(0.0))
                    .collect()
            };
            return Some(bars(
                format!("{first_name} and {}", second_name.to_lowercase()),
                rows.iter().map(|row| name(row)).collect(),
                vec![
                    series(first_name, values(first), Tone::Blue),
                    series(second_name, values(second), Tone::Orange),
                ],
            ));
        }
    }
    if register.slug == "cost-entry" {
        return counted(
            "Amount by category".to_owned(),
            all.iter()
                .map(|row| {
                    (
                        field(Some(row), "category").replace('_', " "),
                        row.number("amount").unwrap_or(0.0),
                    )
                })
                .collect(),
            "Amount",
        );
    }
    let (by, of) = if register.statuses.is_empty() {
        let item = register
            .fields
            .iter()
            .find(|item| matches!(item.kind, RegisterKind::Choice(_)))?;
        (item.name, item.label.to_lowercase())
    } else {
        ("status", "status".to_owned())
    };
    counted(
        format!("{} by {of}", register.title),
        all.iter()
            .map(|row| (field(Some(row), by).replace('_', " "), 1.0))
            .collect(),
        "Records",
    )
}

/// Adds to the page of a menu register what its records say.
fn break_even(row: &Row) -> Vec<Cell> {
    let said = BreakEven::of(row);
    let money =
        |value: Option<f64>| Cell::text(value.map_or(String::new(), |value| format!("{value:.2}")));
    let pieces =
        |value: Option<f64>| Cell::text(value.map_or(String::new(), |value| format!("{value:.0}")));
    vec![
        Cell::Link(row.id.clone()),
        Cell::text(field(Some(row), "name")),
        money(said.variable),
        money(said.margin),
        pieces(said.needed),
        pieces(said.volume),
        money(said.at_volume),
        Cell::Pill(said.state.0.to_owned(), said.state.1),
        Cell::text(said.basis),
    ]
}

pub(super) fn add(register: &Register, all: &[Row], page: &mut Page) {
    findings(register, all, page);
    if register.slug == "cost-model" && !all.is_empty() {
        page.tables.push(table(
            "Break-even",
            &[
                "ID",
                "Product",
                "Cost per piece",
                "Margin per piece",
                "Break-even pieces",
                "Planned",
                "Result at planned",
                "State",
                "Basis",
            ],
            all.iter()
                .map(|row| TableRow {
                    id: row.id.clone(),
                    cells: break_even(row),
                })
                .collect(),
        ));
        page.findings.push(Finding {
            title: "How break-even is counted".to_owned(),
            items: vec![
                "Break-even pieces = fixed costs and tooling / (price - material - work - machine - overheads per piece), rounded up.".to_owned(),
                "It is an estimate from the figures entered, not a measured cost.".to_owned(),
            ],
        });
    }
    // A method register draws its own tables and, where it helps, its own chart.
    if super::method_sheets::add(register.slug, all, page)
        || super::flow_sheets::add(register.slug, all, page)
        || super::guide_sheet::add(register.slug, all, page)
        || super::design_sheets::add(register.slug, all, page) == Some(false)
    {
        return;
    }
    if let Some(chart) = chart(register, all) {
        page.charts.push(chart);
    }
}
