//! The page `claimtimeline`: what happened around a claim, lane by lane on one time line
//! (PRS-000 Section 27, Appendix B template B.3). Nothing is copied or stored: the events are
//! read from the records when the page is shown, and each says why it is there (the same work
//! order, line, product or machine). That a thing happened before a claim does not say that it
//! caused it.

use super::super::claims::ClaimView;
use super::super::*;
use super::operations::table;
use super::{field, rows};
use crate::calendar::{days_from_civil, parts};
use crate::claims_model::pattern_name;
use crate::operations_model::{
    DOWNTIME_TYPE, LOT_ISSUE_TYPE, LOT_TYPE, MAINTENANCE_TYPE, MEETING_ITEM_TYPE,
    PRODUCTION_ORDER_TYPE, SCRAP_TYPE, SHIFT_TYPE,
};
use crate::view_model::{
    Cell, Chart, ChartSeries, DetailPanel, Finding, Kpi, Page, TableRow, Tone,
};

/// How many days before the claim was received an event is shown.
const BEFORE: i64 = 90;

/// The lanes, in the order they are listed.
pub(super) const LANES: [(&str, &str); 8] = [
    ("quality", "Quality"),
    ("failures", "Failures"),
    ("production", "Production"),
    ("material", "Material"),
    ("maintenance", "Maintenance"),
    ("tooling", "Tooling"),
    ("changes", "Process changes"),
    ("measurements", "Measurements"),
];

/// Records of the registers that have a date and name a part, product or process: the
/// register, its lane, the date field, the name of the event and whether it is trouble.
const DATED_REGISTERS: [(&str, &str, &str, &str, bool); 8] = [
    ("nonconformity", "failures", "date", "Nonconformity", true),
    ("return", "failures", "date", "Return", true),
    ("service-case", "quality", "date", "Service case", true),
    ("audit", "quality", "date", "Audit", false),
    ("tooling", "tooling", "due", "Tooling due", false),
    (
        "engineering-change",
        "changes",
        "due",
        "Engineering change due",
        false,
    ),
    (
        "process-improvement",
        "changes",
        "due",
        "Process improvement due",
        false,
    ),
    (
        "development-check",
        "changes",
        "date",
        "Development check",
        false,
    ),
];

/// What a time line is about: a claim, or a problem that is investigated.
#[derive(Default)]
pub(super) struct Subject {
    pub(super) id: String,
    pub(super) product: String,
    pub(super) line: String,
    pub(super) work_order: String,
    /// The production order named, if one is.
    pub(super) order: String,
    /// The machine (a registered asset), when the time line is about one.
    pub(super) machine: String,
    /// The defect pattern of a claim; earlier claims of it are analogues.
    pub(super) pattern: Option<String>,
}

pub(super) struct Event {
    /// Days after 1970-01-01; none for a record without a date.
    pub(super) day: Option<i64>,
    pub(super) date: String,
    pub(super) lane: &'static str,
    pub(super) what: String,
    pub(super) record: String,
    /// Tells this event from the others of the same record; the record itself when it has one.
    pub(super) key: String,
    pub(super) why: &'static str,
    /// A failure, a stop, scrap or another sign that something went wrong.
    pub(super) trouble: bool,
}

pub(super) fn day_of(date: &str) -> Option<i64> {
    let (year, month, day) = parts(date.trim().get(..10)?)?;
    Some(days_from_civil(year, month, day))
}

impl Event {
    pub(super) fn new(
        lane: &'static str,
        date: &str,
        what: String,
        record: &str,
        why: &'static str,
        trouble: bool,
    ) -> Self {
        let day = day_of(date);
        Self {
            date: if day.is_some() {
                date.trim().to_owned()
            } else {
                String::new()
            },
            day,
            lane,
            what,
            record: record.to_owned(),
            key: record.to_owned(),
            why,
            trouble,
        }
    }
}

/// Whether two names are the same, not counting case and outer spaces; an empty one never is.
fn same(one: &str, other: &str) -> bool {
    let one = one.trim();
    !one.is_empty() && one.to_lowercase() == other.trim().to_lowercase()
}

impl DemoApp {
    pub(super) fn page_claim_timeline(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let claims = self.read_claims()?;
        // `claim`, `claim~lane` for one lane, or `claim@record` for one event of it.
        let (chosen, lane, picked) = match select {
            None => (claims.last().map(|view| view.claim.id.clone()), None, None),
            Some(select) => {
                let (select, picked) = match select.split_once('@') {
                    Some((claim, record)) => (claim, Some(record.to_owned())),
                    None => (select, None),
                };
                let (id, lane) = match select.split_once('~') {
                    Some((claim, "all")) => (claim, None),
                    Some((claim, lane)) => (claim, Some(lane.to_owned())),
                    None => (select, None),
                };
                (Some(self.claim_of(id)?.claim.id), lane, picked)
            }
        };
        if let Some(lane) = &lane {
            if !LANES.iter().any(|(id, _)| id == lane) {
                return Err(format!("there is no lane {lane}"));
            }
        }
        let mut page = Page {
            id: "claimtimeline".to_owned(),
            title: "Before the claim".to_owned(),
            description: "What happened around a claim, in production, material, maintenance, \
                          tooling, changes and measurements, on one time line."
                .to_owned(),
            actions: Vec::new(),
            kpis: Vec::new(),
            charts: Vec::new(),
            tables: Vec::new(),
            detail: None,
            findings: Vec::new(),
        };
        let view = chosen.and_then(|id| claims.iter().find(|view| view.claim.id == id));
        page.tables.push(table(
            "Claims",
            &[
                "Claim",
                "Title",
                "Received",
                "Product",
                "Line",
                "Work order",
            ],
            claims
                .iter()
                .rev()
                .map(|view| {
                    let claim = Some(&view.claim);
                    TableRow {
                        id: view.claim.id.clone(),
                        cells: vec![
                            Cell::Link(view.claim.id.clone()),
                            Cell::text(field(claim, "title")),
                            Cell::text(field(claim, "received")),
                            Cell::text(field(claim, "product")),
                            Cell::text(field(claim, "line")),
                            Cell::text(field(claim, "work_order")),
                        ],
                    }
                })
                .collect(),
        ));
        let Some(view) = view else {
            page.findings.push(Finding {
                title: "No claim yet: add a claim to see what happened before it".to_owned(),
                items: Vec::new(),
            });
            return Ok(page);
        };
        let id = view.claim.id.clone();
        let Some(received) = day_of(&field(Some(&view.claim), "received")) else {
            page.findings.push(Finding {
                title: "The claim has no received date (YYYY-MM-DD), so nothing can be placed \
                        before or after it"
                    .to_owned(),
                items: Vec::new(),
            });
            return Ok(page);
        };
        let mut events = self.claim_events(view, &claims)?;
        events.retain(|one| match one.day {
            // Earlier claims of the same kind are analogues, however old.
            Some(day) => received - day <= BEFORE || one.why.starts_with("same defect"),
            None => true,
        });
        events.sort_by(|a, b| {
            (a.day.is_none(), a.day, a.lane, &a.record).cmp(&(
                b.day.is_none(),
                b.day,
                b.lane,
                &b.record,
            ))
        });

        let before = events
            .iter()
            .filter(|one| one.day.is_some_and(|day| day < received))
            .count();
        let trouble = events
            .iter()
            .filter(|one| one.trouble && one.day.is_some_and(|day| day < received))
            .count();
        let undated = events.iter().filter(|one| one.day.is_none()).count();
        let analogues = events
            .iter()
            .filter(|one| one.why.starts_with("same defect") && one.day < Some(received))
            .count();
        let kpi = |label: &str, value: usize, foot: &str, tone: Tone| Kpi {
            label: label.to_owned(),
            value: value.to_string(),
            foot: foot.to_owned(),
            tone,
        };
        page.kpis = vec![
            kpi(
                "Events before",
                before,
                "in the 90 days before it",
                Tone::Blue,
            ),
            kpi(
                "Signs of trouble",
                trouble,
                "failures, stops, scrap before it",
                if trouble > 0 {
                    Tone::Orange
                } else {
                    Tone::Green
                },
            ),
            kpi(
                "Same defect before",
                analogues,
                "earlier claims of this pattern",
                if analogues > 0 {
                    Tone::Red
                } else {
                    Tone::Green
                },
            ),
            kpi("Without a date", undated, "listed last", Tone::Blue),
        ];

        let mut lanes = vec![TableRow {
            id: format!("{id}~all"),
            cells: vec![
                Cell::text("All lanes"),
                Cell::text(events.len().to_string()),
                Cell::text(String::new()),
                Cell::text(String::new()),
            ],
        }];
        for (key, name) in LANES {
            let mine: Vec<&Event> = events.iter().filter(|one| one.lane == key).collect();
            let dated: Vec<&&Event> = mine.iter().filter(|one| one.day.is_some()).collect();
            lanes.push(TableRow {
                id: format!("{id}~{key}"),
                cells: vec![
                    Cell::text(name),
                    Cell::text(mine.len().to_string()),
                    Cell::text(dated.first().map_or("", |one| one.date.as_str())),
                    Cell::text(dated.last().map_or("", |one| one.date.as_str())),
                ],
            });
        }
        page.tables.push(table(
            "Lanes (pick one to see it alone)",
            &["Lane", "Events", "First", "Last"],
            lanes,
        ));

        let shown: Vec<&Event> = events
            .iter()
            .filter(|one| lane.as_deref().is_none_or(|lane| one.lane == lane))
            .collect();
        let lane_name = |key: &str| {
            LANES
                .iter()
                .find(|(id, _)| *id == key)
                .map_or("", |(_, name)| name)
        };
        if let Some(chart) = weeks_chart(&shown, received) {
            page.charts.push(chart);
        }
        let relative = |one: &Event| {
            one.day
                .map_or_else(String::new, |day| match day - received {
                    0 => "0".to_owned(),
                    days => format!("{days:+}"),
                })
        };
        page.tables.push(table(
            &format!(
                "Events{}",
                lane.as_deref()
                    .map_or_else(String::new, |lane| format!(": {}", lane_name(lane)))
            ),
            &[
                "Date",
                "Days",
                "Lane",
                "What happened",
                "Record",
                "Why it is here",
            ],
            shown
                .iter()
                .map(|one| TableRow {
                    id: format!("{id}@{}", one.key),
                    cells: vec![
                        Cell::text(&one.date),
                        Cell::text(relative(one)),
                        Cell::text(lane_name(one.lane)),
                        Cell::text(&one.what),
                        Cell::Link(one.record.clone()),
                        Cell::text(one.why),
                    ],
                })
                .collect(),
        ));

        if let Some(one) = picked
            .as_deref()
            .and_then(|key| events.iter().find(|one| one.key == key))
        {
            let mut fields = vec![
                ("Record".to_owned(), Cell::Link(one.record.clone())),
                ("Lane".to_owned(), Cell::text(lane_name(one.lane))),
                ("Date".to_owned(), Cell::text(&one.date)),
                ("Days from the claim".to_owned(), Cell::text(relative(one))),
                ("Why it is here".to_owned(), Cell::text(one.why)),
            ];
            // What else is on the time line for that day.
            let also: Vec<String> = events
                .iter()
                .filter(|other| other.key != one.key && one.day.is_some() && other.day == one.day)
                .map(|other| format!("{} {}", lane_name(other.lane), other.what))
                .collect();
            fields.push(("Same day".to_owned(), Cell::text(also.join("; "))));
            page.detail = Some(DetailPanel {
                title: one.what.clone(),
                fields,
            });
        }
        page.findings.push(Finding {
            title: "How events are chosen".to_owned(),
            items: vec![
                "Tied to the claim by its own records, its production order or work order, its line, its product, or the machines of those orders.".to_owned(),
                format!("Dated events of the {BEFORE} days before the claim was received and all after it; earlier claims of the same defect however old."),
                "Being earlier does not make an event the cause. Environment and training are not recorded against lines or products, so they are not here.".to_owned(),
            ],
        });
        Ok(page)
    }

    /// The events of a claim: its own papers, and what the records tie to it.
    fn claim_events(
        &mut self,
        view: &ClaimView,
        claims: &[ClaimView],
    ) -> Result<Vec<Event>, String> {
        let claim = Some(&view.claim);
        let subject = Subject {
            id: view.claim.id.clone(),
            product: field(claim, "product"),
            line: field(claim, "line"),
            work_order: field(claim, "work_order"),
            order: field(claim, "order"),
            machine: String::new(),
            pattern: Some(view.pattern()),
        };
        let mut events = vec![Event::new(
            "quality",
            &field(claim, "received"),
            format!("Claim received: {}", field(claim, "title")),
            &view.claim.id,
            "this claim",
            true,
        )];
        for notice in &view.notices {
            events.push(Event::new(
                "quality",
                &field(Some(notice), "date"),
                format!("Notice {}", field(Some(notice), "number")),
                &notice.id,
                "this claim",
                false,
            ));
        }
        for decision in &view.decisions {
            events.push(Event::new(
                "quality",
                &field(Some(decision), "date"),
                format!("Decision: justified {}", field(Some(decision), "justified")),
                &decision.id,
                "this claim",
                false,
            ));
        }
        events.extend(self.events_tied_to(&subject, claims)?);
        Ok(events)
    }

    /// Every event that the records tie to a subject by work order, line, product or machine.
    pub(super) fn events_tied_to(
        &mut self,
        subject: &Subject,
        claims: &[ClaimView],
    ) -> Result<Vec<Event>, String> {
        let all = |app: &Self, type_name: &str| -> Result<Vec<Row>, String> {
            let mut all = rows(&app.query_quality(type_name, None, None)?);
            all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
            Ok(all)
        };
        let orders = all(self, PRODUCTION_ORDER_TYPE)?;
        let work_order = subject.work_order.clone();
        let order_id = subject.order.clone();
        let machine = subject.machine.clone();
        let direct: Vec<&Row> = orders
            .iter()
            .filter(|order| {
                order.id == order_id
                    || same(&work_order, &field(Some(order), "work_order"))
                    || (!machine.is_empty() && field(Some(order), "machine") == machine)
            })
            .collect();
        // What ties a record to those orders, and to their machines.
        let (by_order, by_machine) = if machine.is_empty() {
            ("same work order", "machine of those orders")
        } else {
            ("same machine", "same machine")
        };
        // A machine makes many products: its orders do not bring in all of their line.
        let from_orders = |name: &str| {
            direct
                .iter()
                .filter(|_| machine.is_empty())
                .map(|order| field(Some(order), name))
                .find(|value| !value.is_empty())
                .unwrap_or_default()
        };
        let first_of = |own: &str, name: &str| {
            if own.trim().is_empty() {
                from_orders(name)
            } else {
                own.to_owned()
            }
        };
        let (line, product) = (
            first_of(&subject.line, "line"),
            first_of(&subject.product, "product"),
        );
        // How a record with a line, work order, product and order is tied to the subject.
        let tied = |row: &Row| -> Option<&'static str> {
            let order = field(Some(row), "order");
            if direct.iter().any(|one| one.id == order)
                || same(&work_order, &field(Some(row), "work_order"))
            {
                Some(by_order)
            } else if same(&line, &field(Some(row), "line")) {
                Some("same line")
            } else if same(&product, &field(Some(row), "product")) {
                Some("same product")
            } else {
                None
            }
        };
        let mut events = Vec::new();
        for other in claims.iter().filter(|other| other.claim.id != subject.id) {
            let why = if subject.pattern.as_deref() == Some(other.pattern().as_str()) {
                "same defect pattern"
            } else if same(&product, &field(Some(&other.claim), "product")) {
                "same product"
            } else {
                continue;
            };
            events.push(Event::new(
                "quality",
                &field(Some(&other.claim), "received"),
                format!(
                    "Claim: {} ({})",
                    field(Some(&other.claim), "title"),
                    pattern_name(&other.pattern())
                ),
                &other.claim.id,
                why,
                true,
            ));
        }

        // The orders of the work order and the others of the same line or product.
        let mut near: Vec<(&Row, &'static str)> = Vec::new();
        for order in &orders {
            let why = if direct.iter().any(|one| one.id == order.id) {
                by_order
            } else if let Some(why) = tied(order) {
                why
            } else {
                continue;
            };
            near.push((order, why));
            events.push(Event::new(
                "production",
                &field(Some(order), "planned_start"),
                format!("Order {} planned to start", field(Some(order), "title")),
                &order.id,
                why,
                false,
            ));
        }
        let order_why = |order: &str| {
            near.iter()
                .find(|(one, _)| one.id == order)
                .map(|(_, why)| *why)
        };
        for shift in all(self, SHIFT_TYPE)? {
            let Some(why) = order_why(&field(Some(&shift), "order")) else {
                continue;
            };
            let outcome = field(Some(&shift), "outcome");
            events.push(Event::new(
                "production",
                &field(Some(&shift), "date"),
                format!(
                    "Shift {}: {}",
                    field(Some(&shift), "shift"),
                    outcome.replace('_', " ")
                ),
                &shift.id,
                why,
                outcome == "not_realised" || outcome == "partial",
            ));
        }
        for scrap in all(self, SCRAP_TYPE)? {
            let Some(why) = order_why(&field(Some(&scrap), "order")) else {
                continue;
            };
            events.push(Event::new(
                "failures",
                &field(Some(&scrap), "date"),
                format!(
                    "Scrap {} pieces: {}",
                    field(Some(&scrap), "quantity"),
                    field(Some(&scrap), "reason")
                ),
                &scrap.id,
                why,
                true,
            ));
        }
        for item in all(self, MEETING_ITEM_TYPE)? {
            let Some(why) = tied(&item) else {
                continue;
            };
            let row = Some(&item);
            let date = ["realised", "discussed", "raised"]
                .iter()
                .map(|name| field(row, name))
                .find(|date| day_of(date).is_some())
                .unwrap_or_default();
            let quality = field(row, "meeting") == "quality";
            events.push(Event::new(
                if quality { "quality" } else { "production" },
                &date,
                format!("Meeting item: {}", field(row, "title")),
                &item.id,
                why,
                !field(row, "cause").is_empty() || item.number("downtime").unwrap_or(0.0) > 0.0,
            ));
        }

        // Material issued to those orders, and the lots it came from.
        let lots = all(self, LOT_TYPE)?;
        let mut seen = BTreeSet::new();
        for issue in all(self, LOT_ISSUE_TYPE)? {
            let Some(why) = order_why(&field(Some(&issue), "order")) else {
                continue;
            };
            let lot_id = field(Some(&issue), "lot");
            let Some(lot) = lots.iter().find(|lot| lot.id == lot_id) else {
                continue;
            };
            let name = format!(
                "{} lot {}",
                field(Some(lot), "title"),
                field(Some(lot), "lot")
            );
            let deviation = field(Some(&issue), "deviation");
            events.push(Event::new(
                "material",
                &field(Some(&issue), "date"),
                if deviation.is_empty() {
                    format!("{name} issued")
                } else {
                    format!("{name} issued, deviation: {deviation}")
                },
                &issue.id,
                why,
                !deviation.is_empty(),
            ));
            if seen.insert(lot_id.clone()) {
                let supplier = field(Some(lot), "supplier");
                events.push(Event::new(
                    "material",
                    &field(Some(lot), "received"),
                    format!("{name} received {supplier}").trim_end().to_owned(),
                    &lot.id,
                    why,
                    false,
                ));
            }
        }

        // The machines of the work order, or of the line when the work order names none.
        let mut machines: Vec<String> = Some(machine.clone())
            .filter(|machine| !machine.is_empty())
            .into_iter()
            .chain(direct.iter().map(|order| field(Some(order), "machine")))
            .filter(|machine| !machine.is_empty())
            .collect();
        if machines.is_empty() {
            machines = near
                .iter()
                .filter(|(_, why)| *why == "same line")
                .map(|(order, _)| field(Some(order), "machine"))
                .filter(|machine| !machine.is_empty())
                .collect();
        }
        for one in all(self, MAINTENANCE_TYPE)? {
            if !machines.contains(&field(Some(&one), "machine")) {
                continue;
            }
            let kind = field(Some(&one), "kind");
            events.push(Event::new(
                "maintenance",
                &field(Some(&one), "planned"),
                format!("{kind} maintenance: {}", field(Some(&one), "title")),
                &one.id,
                by_machine,
                kind == "corrective",
            ));
        }
        for stop in all(self, DOWNTIME_TYPE)? {
            let why = if let Some(why) = order_why(&field(Some(&stop), "order")) {
                why
            } else if machines.contains(&field(Some(&stop), "machine")) {
                by_machine
            } else {
                continue;
            };
            let reason = field(Some(&stop), "reason");
            let broken = reason == "breakdown" || reason == "quality_stop";
            events.push(Event::new(
                if broken { "failures" } else { "production" },
                &field(Some(&stop), "date"),
                format!(
                    "Stop of {} minutes: {}",
                    field(Some(&stop), "minutes"),
                    reason.replace('_', " ")
                ),
                &stop.id,
                why,
                reason != "planned_stop" && reason != "changeover",
            ));
        }

        for (slug, lane, date, name, trouble) in DATED_REGISTERS {
            let Some(register) = crate::registers_model::register_of_slug(slug) else {
                continue;
            };
            for row in all(self, register.type_name)? {
                let row_ref = Some(&row);
                let why = if same(&product, &field(row_ref, "product"))
                    || same(&product, &field(row_ref, "part"))
                {
                    "same product"
                } else if same(&line, &field(row_ref, "process")) {
                    "same line"
                } else {
                    continue;
                };
                events.push(Event::new(
                    lane,
                    &field(row_ref, date),
                    format!("{name}: {}", field(row_ref, register.primary)),
                    &row.id,
                    why,
                    trouble,
                ));
            }
        }

        // Values measured on a sample named as the work order.
        if !work_order.trim().is_empty() {
            let result = self.query_measurements(Predicate::Contains {
                field: "sample".to_owned(),
                text: work_order.trim().to_owned(),
            })?;
            for item in &result.items {
                let text = |name: &str| match item.fields.get(name) {
                    Some(PropertyValue::Text { value, .. }) => value.clone(),
                    Some(PropertyValue::DateTime(value) | PropertyValue::EnumValue(value)) => {
                        value.clone()
                    }
                    Some(PropertyValue::Reference(id)) => id.as_str().to_owned(),
                    _ => String::new(),
                };
                if !same(&work_order, &text("sample")) {
                    continue;
                }
                let characteristic = text("characteristic");
                let named = self
                    .fetch_quality(CHARACTERISTIC_TYPE, &characteristic)
                    .ok()
                    .map(|row| field(Some(&row), "name"))
                    .unwrap_or_default();
                let position = match item.fields.get("position") {
                    Some(PropertyValue::Number(position)) => *position,
                    _ => 0.0,
                };
                let mut measured = Event::new(
                    "measurements",
                    &text("date"),
                    format!("{named} measured: {}", text("value")),
                    &text("assignment"),
                    "same work order",
                    false,
                );
                measured.key = format!("{}@{position}", measured.record);
                events.push(measured);
            }
        }
        Ok(events)
    }
}

/// The dated events by the week they fell in, counted from the claim; none when there are none.
fn weeks_chart(events: &[&Event], received: i64) -> Option<Chart> {
    // Week 1 is the seven days before the claim; 0 is the day it came and after.
    let week = |day: i64| {
        if day >= received {
            0
        } else {
            ((received - day - 1) / 7 + 1).min(BEFORE / 7 + 1)
        }
    };
    let oldest = events.iter().filter_map(|one| one.day).map(week).max()?;
    let count = |wanted: bool, at: i64| {
        events
            .iter()
            .filter(|one| one.trouble == wanted && one.day.map(week) == Some(at))
            .count() as f64
    };
    let weeks: Vec<i64> = (0..=oldest).rev().collect();
    let series = |label: &str, wanted: bool, tone: Tone| ChartSeries {
        label: label.to_owned(),
        values: weeks.iter().map(|at| count(wanted, *at)).collect(),
        tone,
    };
    Some(Chart {
        title: "Events by week before the claim".to_owned(),
        points: Vec::new(),
        lines: Vec::new(),
        flagged: Vec::new(),
        bars: vec![
            series("Signs of trouble", true, Tone::Red),
            series("Other events", false, Tone::Blue),
        ],
        labels: weeks
            .iter()
            .map(|at| match at {
                0 => "claim".to_owned(),
                at if *at > BEFORE / 7 => "older".to_owned(),
                at => format!("-{at}w"),
            })
            .collect(),
        forecast: Vec::new(),
        graph: None,
        across: Vec::new(),
    })
}
