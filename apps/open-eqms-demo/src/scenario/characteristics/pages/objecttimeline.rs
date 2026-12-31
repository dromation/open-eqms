//! The page `objecttimeline`: what happened to one product, line, work order or machine, lane by
//! lane on one time line (PRS-000 Section 27). Nothing is copied or stored: the events are tied
//! to the thing by the same rules as those before a claim (`claimtimeline`), and each says why
//! it is there.

use super::super::claims::ClaimView;
use super::super::*;
use super::claimtimeline::{Event, Subject, LANES};
use super::operations::table;
use super::{field, rows};
use crate::operations_model::{MEETING_ITEM_TYPE, PRODUCTION_ORDER_TYPE};
use crate::view_model::{
    Cell, Chart, ChartSeries, DetailPanel, Finding, Kpi, Page, TableRow, Tone,
};

/// The months a chart shows one by one; earlier ones are added up.
const MONTHS: usize = 12;

/// What a time line can be about: the key of its kind, the words for it and the field of the
/// records that names it (none for a machine, which is a registered asset).
const KINDS: [(&str, &str, &str); 4] = [
    ("product", "Product", "product"),
    ("line", "Line", "line"),
    ("workorder", "Work order", "work_order"),
    ("machine", "Machine", ""),
];

/// Something the records name.
struct Thing {
    kind: &'static str,
    /// The first record that names it, or the machine itself: with the kind, its row.
    anchor: String,
    name: String,
    records: usize,
}

impl Thing {
    fn id(&self) -> String {
        format!("{}~{}", self.kind, self.anchor)
    }

    fn words(&self) -> &'static str {
        KINDS
            .iter()
            .find(|(kind, _, _)| *kind == self.kind)
            .map_or("", |(_, words, _)| words)
    }
}

/// Names are the same without regard to case and outer spaces.
fn folded(name: &str) -> String {
    name.trim().to_lowercase()
}

impl DemoApp {
    /// Every product, line, work order and machine the records name.
    fn timeline_things(&mut self, claims: &[ClaimView]) -> Result<Vec<Thing>, String> {
        let mut named = Vec::new();
        for type_name in [PRODUCTION_ORDER_TYPE, MEETING_ITEM_TYPE] {
            let mut all = rows(&self.query_quality(type_name, None, None)?);
            all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
            named.extend(all);
        }
        named.extend(claims.iter().map(|view| view.claim.clone()));
        let mut things: Vec<Thing> = Vec::new();
        for (kind, _, name_field) in KINDS {
            if name_field.is_empty() {
                continue;
            }
            let mut of_kind: Vec<Thing> = Vec::new();
            for row in &named {
                let name = field(Some(row), name_field);
                if name.trim().is_empty() {
                    continue;
                }
                match of_kind
                    .iter_mut()
                    .find(|thing| folded(&thing.name) == folded(&name))
                {
                    Some(thing) => thing.records += 1,
                    None => of_kind.push(Thing {
                        kind,
                        anchor: row.id.clone(),
                        name: name.trim().to_owned(),
                        records: 1,
                    }),
                }
            }
            of_kind.sort_by_key(|thing| folded(&thing.name));
            things.extend(of_kind);
        }
        let orders = rows(&self.query_quality(PRODUCTION_ORDER_TYPE, None, None)?);
        for (id, label) in self.machine_choices()? {
            let records = orders
                .iter()
                .filter(|order| field(Some(order), "machine") == id)
                .count();
            let name = label.strip_prefix(&id).unwrap_or(&label).trim().to_owned();
            things.push(Thing {
                kind: "machine",
                anchor: id,
                name,
                records,
            });
        }
        Ok(things)
    }

    /// The events of a thing, newest first and those without a date last.
    fn thing_events(&mut self, thing: &Thing, claims: &[ClaimView]) -> Result<Vec<Event>, String> {
        let mut subject = Subject::default();
        match thing.kind {
            "product" => subject.product = thing.name.clone(),
            "line" => subject.line = thing.name.clone(),
            "workorder" => subject.work_order = thing.name.clone(),
            _ => subject.machine = thing.anchor.clone(),
        }
        let mut events = self.events_tied_to(&subject, claims)?;
        // Claims that name the line, the work order or a work order of the machine.
        let orders = rows(&self.query_quality(PRODUCTION_ORDER_TYPE, None, None)?);
        let work_orders: BTreeSet<String> = match thing.kind {
            "workorder" => BTreeSet::from([folded(&thing.name)]),
            "machine" => orders
                .iter()
                .filter(|order| field(Some(order), "machine") == thing.anchor)
                .map(|order| folded(&field(Some(order), "work_order")))
                .filter(|work_order| !work_order.is_empty())
                .collect(),
            _ => BTreeSet::new(),
        };
        for view in claims {
            let claim = Some(&view.claim);
            let why = if work_orders.contains(&folded(&field(claim, "work_order"))) {
                "same work order"
            } else if thing.kind == "line" && folded(&field(claim, "line")) == folded(&thing.name) {
                "same line"
            } else {
                continue;
            };
            if events.iter().any(|one| one.record == view.claim.id) {
                continue;
            }
            events.push(Event::new(
                "quality",
                &field(claim, "received"),
                format!("Claim: {}", field(claim, "title")),
                &view.claim.id,
                why,
                true,
            ));
        }
        events.sort_by(|a, b| {
            (a.day.is_none(), std::cmp::Reverse(a.day), a.lane, &a.record).cmp(&(
                b.day.is_none(),
                std::cmp::Reverse(b.day),
                b.lane,
                &b.record,
            ))
        });
        Ok(events)
    }

    pub(super) fn page_object_timeline(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let claims = self.read_claims()?;
        let things = self.timeline_things(&claims)?;
        // `kind~record`, `kind~record~lane` for one lane, `kind~record@event` for one event.
        let (chosen, lane, picked) = match select {
            None => (things.first(), None, None),
            Some(select) => {
                let (select, picked) = match select.split_once('@') {
                    Some((thing, event)) => (thing, Some(event)),
                    None => (select, None),
                };
                let mut parts = select.splitn(3, '~');
                let id = format!(
                    "{}~{}",
                    parts.next().unwrap_or_default(),
                    parts.next().unwrap_or_default()
                );
                let lane = parts.next().filter(|lane| *lane != "all");
                if let Some(lane) = lane {
                    if !LANES.iter().any(|(key, _)| *key == lane) {
                        return Err(format!("there is no lane {lane}"));
                    }
                }
                let thing = things
                    .iter()
                    .find(|thing| thing.id() == id)
                    .ok_or_else(|| format!("there is nothing {id} to show a time line of"))?;
                (Some(thing), lane, picked)
            }
        };
        let mut page = Page {
            id: "objecttimeline".to_owned(),
            title: "Timeline across areas".to_owned(),
            description: "What happened to one product, line, work order or machine, in \
                          quality, production, material, maintenance, tooling, changes and \
                          measurements, on one time line."
                .to_owned(),
            actions: Vec::new(),
            kpis: Vec::new(),
            charts: Vec::new(),
            tables: Vec::new(),
            detail: None,
            findings: Vec::new(),
        };
        page.tables.push(table(
            "What to look at",
            &["Kind", "Name", "Records naming it"],
            things
                .iter()
                .map(|thing| TableRow {
                    id: thing.id(),
                    cells: vec![
                        Cell::text(thing.words()),
                        Cell::text(&thing.name),
                        Cell::text(thing.records.to_string()),
                    ],
                })
                .collect(),
        ));
        let Some(thing) = chosen else {
            page.findings.push(Finding {
                title: "Nothing to follow yet: add a production order, a claim or a machine"
                    .to_owned(),
                items: Vec::new(),
            });
            return Ok(page);
        };
        let id = thing.id();
        let events = self.thing_events(thing, &claims)?;

        let count =
            |wanted: &dyn Fn(&Event) -> bool| events.iter().filter(|one| wanted(one)).count();
        let trouble = count(&|one| one.trouble);
        let kpi = |label: &str, value: usize, foot: String, tone: Tone| Kpi {
            label: label.to_owned(),
            value: value.to_string(),
            foot,
            tone,
        };
        page.kpis = vec![
            kpi(
                "Events",
                events.len(),
                format!("{} {}", thing.words().to_lowercase(), thing.name),
                Tone::Blue,
            ),
            kpi(
                "Signs of trouble",
                trouble,
                "failures, stops, scrap, claims".to_owned(),
                if trouble > 0 {
                    Tone::Orange
                } else {
                    Tone::Green
                },
            ),
            kpi(
                "Lanes with events",
                LANES
                    .iter()
                    .filter(|(key, _)| events.iter().any(|one| one.lane == *key))
                    .count(),
                format!("of {}", LANES.len()),
                Tone::Blue,
            ),
            kpi(
                "Without a date",
                count(&|one| one.day.is_none()),
                "listed last".to_owned(),
                Tone::Blue,
            ),
        ];

        let mut lanes = vec![TableRow {
            id: format!("{id}~all"),
            cells: vec![
                Cell::text("All lanes"),
                Cell::text(events.len().to_string()),
                Cell::text(""),
                Cell::text(""),
            ],
        }];
        for (key, name) in LANES {
            let mine: Vec<&Event> = events.iter().filter(|one| one.lane == key).collect();
            // Newest first, so the first of a lane is the last of the list.
            let dated: Vec<&&Event> = mine.iter().filter(|one| one.day.is_some()).collect();
            lanes.push(TableRow {
                id: format!("{id}~{key}"),
                cells: vec![
                    Cell::text(name),
                    Cell::text(mine.len().to_string()),
                    Cell::text(dated.last().map_or("", |one| one.date.as_str())),
                    Cell::text(dated.first().map_or("", |one| one.date.as_str())),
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
            .filter(|one| lane.is_none_or(|lane| one.lane == lane))
            .collect();
        let lane_name = |key: &str| {
            LANES
                .iter()
                .find(|(id, _)| *id == key)
                .map_or("", |(_, name)| name)
        };
        if let Some(chart) = months_chart(&shown) {
            page.charts.push(chart);
        }
        page.tables.push(table(
            &format!(
                "Events{}",
                lane.map_or_else(String::new, |lane| format!(": {}", lane_name(lane)))
            ),
            &["Date", "Lane", "What happened", "Record", "Why it is here"],
            shown
                .iter()
                .map(|one| TableRow {
                    id: format!("{id}@{}", one.key),
                    cells: vec![
                        Cell::text(&one.date),
                        Cell::text(lane_name(one.lane)),
                        Cell::text(&one.what),
                        Cell::Link(one.record.clone()),
                        Cell::text(one.why),
                    ],
                })
                .collect(),
        ));

        if let Some(one) = picked.and_then(|key| events.iter().find(|one| one.key == key)) {
            // What else is on the time line for that day.
            let also: Vec<String> = events
                .iter()
                .filter(|other| other.key != one.key && one.day.is_some() && other.day == one.day)
                .map(|other| format!("{} {}", lane_name(other.lane), other.what))
                .collect();
            page.detail = Some(DetailPanel {
                title: one.what.clone(),
                fields: vec![
                    ("Record".to_owned(), Cell::Link(one.record.clone())),
                    ("Lane".to_owned(), Cell::text(lane_name(one.lane))),
                    ("Date".to_owned(), Cell::text(&one.date)),
                    ("Why it is here".to_owned(), Cell::text(one.why)),
                    ("Same day".to_owned(), Cell::text(also.join("; "))),
                ],
            });
        }
        page.findings.push(Finding {
            title: "How events are chosen".to_owned(),
            items: vec![
                "Tied by the production orders, work order, line, product or machine that the records name. A name has to be written the same way, apart from capital letters.".to_owned(),
                "A product shows the machines only where a stop or an order names them.".to_owned(),
                "Events on the same days are not by that cause and effect. Environment and training are not recorded against lines or products, so they are not here.".to_owned(),
            ],
        });
        Ok(page)
    }
}

/// A month as a number that counts on from year to year; none for a record without a date.
fn month_of(one: &Event) -> Option<i64> {
    let (year, month, _) = crate::calendar::parts(one.date.get(..10)?)?;
    Some(year * 12 + month - 1)
}

/// The dated events by month, the latest [`MONTHS`] one by one, those without any event too;
/// none when no event has a date.
fn months_chart(events: &[&Event]) -> Option<Chart> {
    let months: Vec<i64> = events.iter().filter_map(|one| month_of(one)).collect();
    let (first, last) = (*months.iter().min()?, *months.iter().max()?);
    let start = first.max(last - MONTHS as i64 + 1);
    // One bar for everything before the months that are shown, when there is any.
    let older = (first < start).then_some(None);
    let bars: Vec<Option<i64>> = older.into_iter().chain((start..=last).map(Some)).collect();
    let count = |wanted: bool, bar: Option<i64>| {
        events
            .iter()
            .filter(|one| one.trouble == wanted)
            .filter_map(|one| month_of(one))
            .filter(|month| bar.map_or(*month < start, |bar| *month == bar))
            .count() as f64
    };
    let series = |name: &str, wanted: bool, tone: Tone| ChartSeries {
        label: name.to_owned(),
        values: bars.iter().map(|bar| count(wanted, *bar)).collect(),
        tone,
    };
    Some(Chart {
        title: "Events by month".to_owned(),
        points: Vec::new(),
        lines: Vec::new(),
        flagged: Vec::new(),
        bars: vec![
            series("Signs of trouble", true, Tone::Red),
            series("Other events", false, Tone::Blue),
        ],
        labels: bars
            .iter()
            .map(|bar| {
                bar.map_or_else(
                    || "older".to_owned(),
                    |month| format!("{}-{:02}", month.div_euclid(12), month.rem_euclid(12) + 1),
                )
            })
            .collect(),
        forecast: Vec::new(),
        graph: None,
        across: Vec::new(),
    })
}
