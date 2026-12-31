//! What the registers of the development and production methods say (PRS-000 Sections 42.7
//! and 43), and how reliable the machines have been (43.4). Worked out from the records every
//! time (`method_sheets_model`); nothing is stored.

use std::collections::BTreeMap;

use super::super::*;
use super::field;
use super::operations::table;
use crate::asset_model::ASSET_OBJECT_TYPE_NAME;
use crate::forecast::recurrence;
use crate::method_sheets_model::{balance, kano, kano_tally, make_or_buy, pugh, Kano};
use crate::operations_model::DOWNTIME_TYPE;
use crate::view_model::{Cell, Chart, ChartSeries, Finding, Page, TableRow, Tone};

pub(super) fn finding(page: &mut Page, title: &str, items: Vec<String>) {
    if !items.is_empty() {
        page.findings.push(Finding {
            title: title.to_owned(),
            items,
        });
    }
}

pub(super) fn text(row: &Row, name: &str) -> String {
    field(Some(row), name).trim().to_owned()
}

/// The records by a key, the keys and the records in the order first met.
pub(super) fn grouped<K: PartialEq>(all: &[Row], key: impl Fn(&Row) -> K) -> Vec<(K, Vec<&Row>)> {
    let mut groups: Vec<(K, Vec<&Row>)> = Vec::new();
    for row in all {
        let key = key(row);
        match groups.iter_mut().find(|(known, _)| *known == key) {
            Some((_, rows)) => rows.push(row),
            None => groups.push((key, vec![row])),
        }
    }
    groups
}

fn bars(title: String, labels: Vec<String>, label: &str, values: Vec<f64>) -> Chart {
    Chart {
        title,
        points: Vec::new(),
        lines: Vec::new(),
        flagged: Vec::new(),
        bars: vec![ChartSeries {
            label: label.to_owned(),
            values,
            tone: Tone::Blue,
        }],
        labels,
        forecast: Vec::new(),
        graph: None,
        across: Vec::new(),
    }
}

fn percent(share: Option<f64>) -> String {
    share.map_or_else(|| "-".to_owned(), |share| format!("{:.0} %", share * 100.0))
}

fn kano_sheet(all: &[Row], page: &mut Page) {
    let answer = |row: &Row, name: &str| {
        let said = text(row, name);
        if said.is_empty() {
            "neutral".to_owned()
        } else {
            said
        }
    };
    let mut rows = Vec::new();
    let mut doubtful = Vec::new();
    let groups = grouped(all, |row| {
        (text(row, "product"), text(row, "name").to_lowercase())
    });
    for ((product, _), records) in groups {
        let said: Vec<Kano> = records
            .iter()
            .filter_map(|row| kano(&answer(row, "functional"), &answer(row, "dysfunctional")))
            .collect();
        let Some(tally) = kano_tally(&said) else {
            continue;
        };
        let first = records[0];
        let name = text(first, "name");
        let count = |kind: Kano| {
            let at = Kano::ALL.iter().position(|known| *known == kind);
            tally.counts[at.unwrap_or(0)]
        };
        let odd = count(Kano::Reverse) + count(Kano::Questionable);
        if 2 * odd >= tally.answers {
            doubtful.push(format!(
                "{name}: {odd} of {} answers are reverse or questionable: check the questions",
                tally.answers
            ));
        }
        rows.push(TableRow {
            id: first.id.clone(),
            cells: vec![
                Cell::Link(first.id.clone()),
                Cell::text(product),
                Cell::text(name),
                Cell::text(tally.answers.to_string()),
                Cell::text(count(Kano::MustBe).to_string()),
                Cell::text(count(Kano::OneDimensional).to_string()),
                Cell::text(count(Kano::Attractive).to_string()),
                Cell::text(count(Kano::Indifferent).to_string()),
                Cell::pill(tally.category.text().to_owned()),
                Cell::text(percent(tally.better)),
                Cell::text(percent(tally.worse)),
            ],
        });
    }
    if rows.is_empty() {
        return;
    }
    page.tables.push(table(
        "What the answers make of each feature",
        &[
            "ID",
            "Product or group",
            "Feature",
            "Answers",
            "Must-be",
            "One-dimensional",
            "Attractive",
            "Indifferent",
            "Category",
            "Better",
            "Worse",
        ],
        rows,
    ));
    finding(page, "features whose answers are doubtful", doubtful);
    finding(
        page,
        "How Kano is counted",
        vec![
            "The usual evaluation table turns each pair of answers into a category; the category of a feature is the most frequent one, and in a tie must-be comes before one-dimensional, attractive and indifferent.".to_owned(),
            "Better = share of answers that are attractive or one-dimensional; worse = share that are one-dimensional or must-be, shown negative.".to_owned(),
        ],
    );
}

fn pugh_sheet(all: &[Row], page: &mut Page) {
    let score = |row: &Row| match text(row, "score").as_str() {
        "better" => 1,
        "worse" => -1,
        _ => 0,
    };
    let weight = |row: &Row| row.number("weight").unwrap_or(1.0);
    let mut rows = Vec::new();
    let (mut unequal, mut weights) = (Vec::new(), Vec::new());
    for (decision, records) in grouped(all, |row| text(row, "decision")) {
        let owned: Vec<Row> = records.into_iter().cloned().collect();
        let criteria: Vec<String> = grouped(&owned, |row| text(row, "name").to_lowercase())
            .into_iter()
            .map(|(criterion, scored)| {
                if scored.iter().any(|row| weight(row) != weight(scored[0])) {
                    weights.push(format!(
                        "{decision}: the criterion {criterion} has more than one weight"
                    ));
                }
                criterion
            })
            .collect();
        let mut concepts: Vec<_> = grouped(&owned, |row| text(row, "concept"))
            .into_iter()
            .map(|(concept, scored)| {
                // A criterion scored twice for a concept counts once: the later record.
                let latest: Vec<(&str, &&Row)> = criteria
                    .iter()
                    .filter_map(|criterion| {
                        scored
                            .iter()
                            .rev()
                            .find(|row| text(row, "name").to_lowercase() == *criterion)
                            .map(|row| (criterion.as_str(), row))
                    })
                    .collect();
                if latest.len() < criteria.len() {
                    unequal.push(format!(
                        "{decision}: {concept} is scored on {} of {} criteria",
                        latest.len(),
                        criteria.len()
                    ));
                }
                let scores: Vec<_> = latest
                    .iter()
                    .map(|(_, row)| (score(row), weight(row)))
                    .collect();
                (concept, scored[0].id.clone(), pugh(&scores))
            })
            .collect();
        concepts.sort_by(|a, b| b.2.weighted.total_cmp(&a.2.weighted));
        for (concept, id, found) in concepts {
            rows.push(TableRow {
                id: id.clone(),
                cells: vec![
                    Cell::Link(id),
                    Cell::text(decision.clone()),
                    Cell::text(concept),
                    Cell::text(found.better.to_string()),
                    Cell::text(found.same.to_string()),
                    Cell::text(found.worse.to_string()),
                    Cell::text(found.weighted.to_string()),
                ],
            });
        }
    }
    if rows.is_empty() {
        return;
    }
    page.tables.push(table(
        "Each concept against the datum",
        &[
            "ID",
            "Decision",
            "Concept",
            "Better",
            "Same",
            "Worse",
            "Weighted sum",
        ],
        rows,
    ));
    finding(page, "concepts not scored on every criterion", unequal);
    finding(page, "criteria with differing weights", weights);
}

fn make_buy_sheet(all: &[Row], page: &mut Page) {
    let money =
        |value: Option<f64>| Cell::text(value.map_or(String::new(), |value| format!("{value:.2}")));
    let rows: Vec<TableRow> = all
        .iter()
        .filter_map(|row| {
            let make_each = row.number("make_each")?;
            let buy_each = row.number("buy_each")?;
            let make_fixed = row.number("make_fixed").unwrap_or(0.0);
            let buy_fixed = row.number("buy_fixed").unwrap_or(0.0);
            let pieces = row.number("pieces");
            let found = make_or_buy(make_each, make_fixed, buy_each, buy_fixed, pieces);
            let meet = found.equal_at.map(|at| format!("{at:.0}"));
            let says = match (&meet, found.make.zip(found.buy)) {
                // Above the meeting point the way that costs less each wins.
                (Some(at), _) if buy_each > make_each => format!("make above {at} pieces"),
                (Some(at), _) => format!("buy above {at} pieces"),
                (None, _) => {
                    let make = (make_fixed, make_each);
                    let buy = (buy_fixed, buy_each);
                    if make == buy {
                        "the same at any number".to_owned()
                    } else if make.0 <= buy.0 && make.1 <= buy.1 {
                        "make at any number".to_owned()
                    } else {
                        "buy at any number".to_owned()
                    }
                }
            };
            let cheaper = found.make.zip(found.buy).map_or("", |(make, buy)| {
                if make < buy {
                    "make"
                } else if buy < make {
                    "buy"
                } else {
                    "equal"
                }
            });
            Some(TableRow {
                id: row.id.clone(),
                cells: vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(text(row, "name")),
                    Cell::text(meet.unwrap_or_default()),
                    Cell::text(says),
                    money(found.make),
                    money(found.buy),
                    Cell::text(cheaper),
                ],
            })
        })
        .collect();
    if rows.is_empty() {
        return;
    }
    page.tables.push(table(
        "Where making and buying cost the same",
        &[
            "ID",
            "Part or service",
            "Same cost at",
            "On cost",
            "Make, total",
            "Buy, total",
            "Cheaper as planned",
        ],
        rows,
    ));
    finding(
        page,
        "What the figure leaves out",
        vec![
            "Cost only, from the figures entered: capacity, quality, supply risk, know-how and lead time are not in it.".to_owned(),
        ],
    );
}

fn line_sheet(all: &[Row], page: &mut Page) {
    let mut lines = Vec::new();
    let mut station_rows = Vec::new();
    let (mut over, mut takts) = (Vec::new(), Vec::new());
    for (line, records) in grouped(all, |row| text(row, "line")) {
        let owned: Vec<Row> = records.into_iter().cloned().collect();
        let stations: Vec<(String, String, usize, f64)> =
            grouped(&owned, |row| text(row, "station"))
                .into_iter()
                .map(|(station, tasks)| {
                    let seconds = tasks.iter().filter_map(|row| row.number("seconds")).sum();
                    (station, tasks[0].id.clone(), tasks.len(), seconds)
                })
                .collect();
        let said: Vec<f64> = owned
            .iter()
            .filter_map(|row| row.number("takt"))
            .filter(|takt| *takt > 0.0)
            .collect();
        let takt = said.iter().copied().reduce(f64::min);
        if said.iter().any(|one| Some(*one) != takt) {
            takts.push(format!(
                "{line}: more than one takt time is given; the shortest is used"
            ));
        }
        let times: Vec<f64> = stations.iter().map(|station| station.3).collect();
        let Some(found) = balance(&times, takt) else {
            continue;
        };
        for (station, id, tasks, seconds) in &stations {
            let late = takt.is_some_and(|takt| *seconds > takt);
            if late {
                over.push(format!(
                    "{line}, {station}: {seconds} s against a takt of {} s",
                    takt.unwrap_or_default()
                ));
            }
            station_rows.push(TableRow {
                id: id.clone(),
                cells: vec![
                    Cell::Link(id.clone()),
                    Cell::text(line.clone()),
                    Cell::text(station.clone()),
                    Cell::text(tasks.to_string()),
                    Cell::text(seconds.to_string()),
                    Cell::text((found.cycle - seconds).to_string()),
                ],
            });
        }
        let first = owned[0].id.clone();
        lines.push(TableRow {
            id: first.clone(),
            cells: vec![
                Cell::Link(first),
                Cell::text(line.clone()),
                Cell::text(found.stations.to_string()),
                Cell::text(found.work.to_string()),
                Cell::text(found.cycle.to_string()),
                Cell::text(percent(Some(found.efficiency))),
                Cell::text(takt.map_or_else(String::new, |takt| takt.to_string())),
                Cell::text(
                    found
                        .fewest
                        .map_or_else(String::new, |fewest| fewest.to_string()),
                ),
            ],
        });
        // The first line is drawn; the others are in the table.
        if page.charts.is_empty() {
            page.charts.push(bars(
                format!("Seconds at each station: {line}"),
                stations.iter().map(|station| station.0.clone()).collect(),
                "Seconds",
                times,
            ));
        }
    }
    if lines.is_empty() {
        return;
    }
    page.tables.push(table(
        "Balance of each line",
        &[
            "ID",
            "Line",
            "Stations",
            "Work, s",
            "Slowest station, s",
            "Balance",
            "Takt, s",
            "Fewest stations",
        ],
        lines,
    ));
    page.tables.push(table(
        "Stations",
        &[
            "ID",
            "Line",
            "Station",
            "Elements",
            "Seconds",
            "Idle beside the slowest, s",
        ],
        station_rows,
    ));
    finding(page, "stations over the takt time", over);
    finding(page, "takt times that differ", takts);
}

/// Adds what the records of a method register say; false for any other register.
pub(super) fn add(slug: &str, all: &[Row], page: &mut Page) -> bool {
    match slug {
        "kano-answer" => kano_sheet(all, page),
        "pugh-score" => pugh_sheet(all, page),
        "make-buy" => make_buy_sheet(all, page),
        "line-task" => line_sheet(all, page),
        _ => return false,
    }
    true
}

impl DemoApp {
    /// For each market the requirements said to apply there that are not yet shown to be met.
    /// What applies is what the organization entered: nothing is assumed about any market.
    pub(super) fn market_gaps(&mut self, markets: &[Row], page: &mut Page) -> Result<(), String> {
        if markets.is_empty() {
            return Ok(());
        }
        let mut requirements =
            rows(&self.query_quality("registry.compliance_requirement", None, None)?);
        requirements.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let mut gaps = Vec::new();
        let mut counts = Vec::new();
        let mut unreviewed = Vec::new();
        for market in markets {
            let name = text(market, "name");
            let status = text(market, "status");
            let here: Vec<&Row> = requirements
                .iter()
                .filter(|row| text(row, "market") == market.id)
                .collect();
            if here.is_empty() && status != "withdrawn" {
                unreviewed.push(format!("{} {name} ({status})", market.id));
            }
            let mut open = 0;
            for row in &here {
                let state = text(row, "status");
                let why = match state.as_str() {
                    "not_applicable" => continue,
                    "gap" => "a gap",
                    "compliant" if text(row, "evidence").is_empty() => "no evidence named",
                    "compliant" => continue,
                    _ => "not assessed",
                };
                open += 1;
                // The row is the market's: this page can show it; the requirement is named.
                gaps.push(TableRow {
                    id: market.id.clone(),
                    cells: vec![
                        Cell::Link(market.id.clone()),
                        Cell::text(row.id.clone()),
                        Cell::text(name.clone()),
                        Cell::text(status.clone()),
                        Cell::text(text(row, "product")),
                        Cell::text(text(row, "name")),
                        Cell::text(why),
                    ],
                });
            }
            counts.push(TableRow {
                id: market.id.clone(),
                cells: vec![
                    Cell::Link(market.id.clone()),
                    Cell::text(name),
                    Cell::pill(status),
                    Cell::text(here.len().to_string()),
                    Cell::text(open.to_string()),
                ],
            });
        }
        page.tables.push(table(
            "Requirements of each market",
            &["ID", "Market", "State", "Requirements", "Open"],
            counts,
        ));
        if !gaps.is_empty() {
            page.tables.push(table(
                "Requirements not yet shown to be met",
                &[
                    "ID",
                    "Requirement ID",
                    "Market",
                    "State",
                    "Product",
                    "Requirement",
                    "Why open",
                ],
                gaps,
            ));
        }
        finding(
            page,
            "markets with no requirement entered: nothing has been reviewed",
            unreviewed,
        );
        Ok(())
    }

    /// How long the breakdowns of each machine stopped it and how far apart they came.
    pub(super) fn reliability(&mut self, page: &mut Page) -> Result<(), String> {
        let mut machines = BTreeMap::<String, (usize, f64, Vec<i64>)>::new();
        for stop in rows(&self.query_quality(DOWNTIME_TYPE, None, None)?) {
            if stop.text("reason").as_deref() != Some("breakdown") {
                continue;
            }
            let Some(machine) = stop.text("machine") else {
                continue;
            };
            let entry = machines.entry(machine).or_default();
            entry.0 += 1;
            entry.1 += stop.number("minutes").unwrap_or(0.0);
            let date = stop.text("date").unwrap_or_default();
            if let Some((year, month, day)) = crate::calendar::parts(&date) {
                entry
                    .2
                    .push(crate::calendar::days_from_civil(year, month, day));
            }
        }
        if machines.is_empty() {
            return Ok(());
        }
        let mut table_rows = Vec::new();
        for (id, (stops, minutes, days)) in machines {
            let name = self
                .fetch_object(ASSET_OBJECT_TYPE_NAME, &id)?
                .text("identity_label")
                .unwrap_or_default();
            table_rows.push(TableRow {
                id: id.clone(),
                cells: vec![
                    Cell::Link(id),
                    Cell::text(name),
                    Cell::text(stops.to_string()),
                    Cell::text(minutes.to_string()),
                    Cell::text(format!("{:.0}", minutes / stops as f64)),
                    Cell::text(
                        recurrence(&days)
                            .map_or_else(|| "-".to_owned(), |found| format!("{:.1}", found.every)),
                    ),
                ],
            });
        }
        page.tables.push(table(
            "Reliability of the machines",
            &[
                "ID",
                "Machine",
                "Breakdowns",
                "Minutes stopped",
                "Mean minutes to restore",
                "Mean days between",
            ],
            table_rows,
        ));
        finding(
            page,
            "How reliability is counted",
            vec![
                "From the breakdowns reported as downtime: the minutes are those the machine stood, waiting included, not the repair alone.".to_owned(),
                "Days between are calendar days from breakdowns on at least three dated days, not operating hours.".to_owned(),
            ],
        );
        Ok(())
    }
}
