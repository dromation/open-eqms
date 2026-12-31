//! Pages `methodvalidation` and `cleaningvalidation` (PRS-000 Sections 40.3 and 40.4). Each is
//! its register and what `lab_validation_model` makes of the values entered; nothing is stored.

use super::super::*;
use super::field;
use super::operations::{kpi, table};
use crate::lab_validation_model::{carryover, line, mean, relative_spread, Carryover, Changeover};
use crate::view_model::{Cell, Chart, Finding, Page, PageAction, TableRow, Tone};

/// The fewest concentrations of a linearity, determinations and levels of an accuracy and of a
/// repeatability, and determinations of a repeatability at one level (ICH Q2).
const CONCENTRATIONS: usize = 5;
const DETERMINATIONS: usize = 9;
const LEVELS: usize = 3;
const AT_ONE_LEVEL: usize = 6;

/// What a test of a method shows.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Verdict {
    Met,
    NotMet,
    NoCriterion,
    TooFew,
}

impl Verdict {
    fn cell(self) -> Cell {
        let (said, tone) = match self {
            Verdict::Met => ("met", Tone::Green),
            Verdict::NotMet => ("not met", Tone::Red),
            Verdict::NoCriterion => ("no criterion", Tone::Blue),
            Verdict::TooFew => ("too few values", Tone::Orange),
        };
        Cell::Pill(said.to_owned(), tone)
    }
}

/// Four figures at most, without noughts at the end.
fn short(value: f64) -> String {
    let text = format!("{value:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Whether a row names the record: by its id or by its name, capitals aside.
fn names(said: &str, record: &Row) -> bool {
    let said = said.trim();
    !said.is_empty()
        && (said == record.id
            || said.to_lowercase() == field(Some(record), "name").trim().to_lowercase())
}

/// The values of each level, levels in order.
fn by_level(results: &[&Row]) -> Vec<(f64, Vec<f64>)> {
    let mut levels: Vec<(f64, Vec<f64>)> = Vec::new();
    for row in results {
        let (Some(level), Some(value)) = (row.number("level"), row.number("value")) else {
            continue;
        };
        match levels.iter_mut().find(|(known, _)| *known == level) {
            Some((_, values)) => values.push(value),
            None => levels.push((level, vec![value])),
        }
    }
    levels.sort_by(|a, b| a.0.total_cmp(&b.0));
    levels
}

/// One test of a method: what came out, what was asked, from how many values, and the verdict.
struct Shown {
    test: &'static str,
    result: String,
    asked: String,
    values: usize,
    verdict: Verdict,
}

fn judged(enough: bool, asked: Option<f64>, met: impl FnOnce(f64) -> bool) -> Verdict {
    match asked {
        _ if !enough => Verdict::TooFew,
        None => Verdict::NoCriterion,
        Some(limit) if met(limit) => Verdict::Met,
        Some(_) => Verdict::NotMet,
    }
}

fn linearity(method: &Row, results: &[&Row]) -> Shown {
    let points: Vec<(f64, f64)> = results
        .iter()
        .filter_map(|row| row.number("level").zip(row.number("value")))
        .collect();
    let fit = line(&points);
    let enough = by_level(results).len() >= CONCENTRATIONS && fit.is_some();
    let asked = method.number("r2");
    Shown {
        test: "Linearity",
        result: fit.map_or_else(String::new, |fit| {
            let limits = fit
                .detection_limit()
                .zip(fit.quantitation_limit())
                .map_or_else(String::new, |(seen, measured)| {
                    format!(", LOD {}, LOQ {}", short(seen), short(measured))
                });
            format!(
                "r² {:.5}, slope {}, intercept {}{limits}",
                fit.r_squared,
                short(fit.slope),
                short(fit.intercept)
            )
        }),
        asked: asked.map_or_else(String::new, |least| format!("r² at least {}", short(least))),
        values: points.len(),
        verdict: judged(enough, asked, |least| {
            fit.is_some_and(|fit| fit.r_squared >= least)
        }),
    }
}

fn accuracy(method: &Row, results: &[&Row]) -> Shown {
    let recoveries: Vec<f64> = results
        .iter()
        .filter_map(|row| row.number("level").zip(row.number("value")))
        .filter(|(added, _)| *added != 0.0)
        .map(|(added, found)| found / added * 100.0)
        .collect();
    let average = mean(&recoveries);
    let enough = recoveries.len() >= DETERMINATIONS && by_level(results).len() >= LEVELS;
    let (low, high) = (
        method.number("recovery_low"),
        method.number("recovery_high"),
    );
    let asked = match (low, high) {
        (Some(low), Some(high)) => format!("{} to {} %", short(low), short(high)),
        (Some(low), None) => format!("at least {} %", short(low)),
        (None, Some(high)) => format!("at most {} %", short(high)),
        (None, None) => String::new(),
    };
    Shown {
        test: "Accuracy",
        result: average.map_or_else(String::new, |average| {
            format!("mean recovery {average:.2} %")
        }),
        asked,
        values: recoveries.len(),
        verdict: judged(enough, low.or(high), |_| {
            average.is_some_and(|average| {
                low.is_none_or(|low| average >= low) && high.is_none_or(|high| average <= high)
            })
        }),
    }
}

/// The precision of the values of one test: the largest spread of any level.
fn precision(test: &'static str, asked: Option<f64>, results: &[&Row], strict: bool) -> Shown {
    let levels = by_level(results);
    let worst = levels
        .iter()
        .filter_map(|(_, values)| relative_spread(values))
        .max_by(f64::total_cmp);
    let values = levels.iter().map(|(_, values)| values.len()).sum::<usize>();
    let enough = worst.is_some()
        && (!strict
            || (levels.len() >= LEVELS && values >= DETERMINATIONS)
            || levels
                .iter()
                .any(|(_, values)| values.len() >= AT_ONE_LEVEL));
    Shown {
        test,
        result: worst.map_or_else(String::new, |worst| format!("RSD {worst:.2} %")),
        asked: asked.map_or_else(String::new, |most| format!("at most {} %", short(most))),
        values,
        verdict: judged(enough, asked, |most| {
            worst.is_some_and(|worst| worst <= most)
        }),
    }
}

/// The figures of one swab: what was found, corrected for what a swab picks up.
fn corrected(sample: &Row) -> Option<f64> {
    let found = sample.number("found")?;
    let picked_up = sample
        .number("recovery")
        .filter(|share| *share > 0.0)
        .unwrap_or(100.0);
    Some(found / picked_up * 100.0)
}

fn change_of(row: &Row) -> Carryover {
    carryover(Changeover {
        exposure: row.number("pde"),
        previous_dose: row.number("previous_dose"),
        batch: row.number("batch").unwrap_or(0.0),
        dose: row.number("dose").unwrap_or(0.0),
    })
}

/// The limit of one swab, µg: the share of the carryover that falls on its area.
fn swab_limit(change: &Row) -> Option<f64> {
    let limit = change_of(change).limit()?;
    let surface = change.number("surface").filter(|area| *area > 0.0)?;
    let swab = change.number("swab").filter(|area| *area > 0.0)?;
    Some(limit * 1000.0 * swab / surface)
}

fn say(page: &mut Page, title: &str, items: Vec<String>) {
    if !items.is_empty() {
        page.findings.push(Finding {
            title: title.to_owned(),
            items,
        });
    }
}

fn adds(page: &mut Page, label: &str, slug: &str) {
    page.actions.push(PageAction {
        label: label.to_owned(),
        command: format!("add-record {slug}"),
    });
}

impl DemoApp {
    fn entered(&mut self, type_name: &str) -> Result<Vec<Row>, String> {
        let mut all = rows(&self.query_quality(type_name, None, None)?);
        all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        Ok(all)
    }

    pub(super) fn page_method_validation(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut page = self.page_register("methodvalidation", select)?;
        adds(&mut page, "New method result", "method-result");
        let methods = self.entered("registry.analytical_method")?;
        let results = self.entered("registry.method_result")?;
        let picked = select
            .and_then(|id| methods.iter().find(|method| method.id == id))
            .or_else(|| methods.first());

        let mut shown = Vec::new();
        let (mut met, mut failed, mut short_of) = (0, 0, 0);
        for method in &methods {
            let of = |test: &str| {
                results
                    .iter()
                    .filter(|row| {
                        field(Some(row), "test") == test && names(&field(Some(row), "name"), method)
                    })
                    .collect::<Vec<_>>()
            };
            let mut tests = Vec::new();
            let lines = of("linearity");
            if !lines.is_empty() {
                tests.push(linearity(method, &lines));
            }
            let added = of("accuracy");
            if !added.is_empty() {
                tests.push(accuracy(method, &added));
            }
            let same_day = of("repeatability");
            if !same_day.is_empty() {
                tests.push(precision(
                    "Repeatability",
                    method.number("rsd"),
                    &same_day,
                    true,
                ));
            }
            let other_days = of("intermediate");
            if !other_days.is_empty() {
                tests.push(precision(
                    "Intermediate precision",
                    method.number("irsd"),
                    &other_days,
                    false,
                ));
            }
            for test in tests {
                match test.verdict {
                    Verdict::Met => met += 1,
                    Verdict::NotMet => failed += 1,
                    Verdict::TooFew => short_of += 1,
                    Verdict::NoCriterion => {}
                }
                shown.push(TableRow {
                    id: method.id.clone(),
                    cells: vec![
                        Cell::Link(method.id.clone()),
                        Cell::text(field(Some(method), "name")),
                        Cell::text(test.test),
                        Cell::text(test.result),
                        Cell::text(test.asked),
                        Cell::text(test.values.to_string()),
                        test.verdict.cell(),
                    ],
                });
            }
        }
        page.kpis = vec![
            kpi("Methods", methods.len(), "analytical methods", Tone::Blue),
            kpi("Criteria met", met, "tests of methods", Tone::Green),
            kpi(
                "Not met",
                failed,
                "tests of methods",
                if failed > 0 { Tone::Red } else { Tone::Green },
            ),
            kpi(
                "Too few values",
                short_of,
                "to say anything",
                if short_of > 0 {
                    Tone::Orange
                } else {
                    Tone::Green
                },
            ),
        ];
        page.charts.clear();
        if let Some(method) = picked {
            let points: Vec<(f64, f64)> = results
                .iter()
                .filter(|row| {
                    field(Some(row), "test") == "linearity"
                        && names(&field(Some(row), "name"), method)
                })
                .filter_map(|row| row.number("level").zip(row.number("value")))
                .collect();
            if !points.is_empty() {
                page.charts.push(Chart {
                    title: format!("Response against amount: {}", field(Some(method), "name")),
                    points: points.iter().map(|point| point.1).collect(),
                    lines: Vec::new(),
                    flagged: Vec::new(),
                    bars: Vec::new(),
                    labels: Vec::new(),
                    forecast: Vec::new(),
                    graph: None,
                    across: points.iter().map(|point| point.0).collect(),
                });
            }
        }
        if !shown.is_empty() {
            page.tables.push(table(
                "What the results show",
                &[
                    "ID", "Method", "Test", "Result", "Asked", "Values", "Verdict",
                ],
                shown,
            ));
        }
        let unknown: Vec<String> = results
            .iter()
            .filter(|row| {
                !methods
                    .iter()
                    .any(|method| names(&field(Some(row), "name"), method))
            })
            .map(|row| format!("{}: {}", row.id, field(Some(row), "name")))
            .collect();
        say(
            &mut page,
            "Results of a method that is not entered",
            unknown,
        );
        if !methods.is_empty() {
            say(
                &mut page,
                "How it is counted",
                vec![
                    format!("Linearity: a least-squares line of response against amount, from at least {CONCENTRATIONS} concentrations; LOD = 3.3 s / slope and LOQ = 10 s / slope, s the spread about the line."),
                    format!("Accuracy: found over added, at least {DETERMINATIONS} determinations over {LEVELS} levels. Repeatability: the largest RSD of a level, with those numbers or {AT_ONE_LEVEL} at one level."),
                    "The criteria are those entered for the method. Specificity and robustness are not worked out here; they are shown by their own records.".to_owned(),
                ],
            );
        }
        Ok(page)
    }

    pub(super) fn page_cleaning_validation(
        &mut self,
        select: Option<&str>,
    ) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let changes = self.entered("registry.cleaning_limit")?;
        let samples = self.entered("registry.cleaning_sample")?;
        // A changeover, or the changeover of a swab that was clicked.
        let picked = select
            .and_then(|id| {
                changes.iter().find(|change| change.id == id).or_else(|| {
                    let sample = samples.iter().find(|row| row.id == id)?;
                    changes
                        .iter()
                        .find(|change| names(&field(Some(sample), "changeover"), change))
                })
            })
            .or_else(|| changes.first());
        // The register knows only its own records: a swab is shown as its changeover.
        let chosen = select.and(picked).map(|change| change.id.clone());
        let mut page = self.page_register("cleaningvalidation", chosen.as_deref())?;
        adds(&mut page, "New cleaning swab", "cleaning-sample");
        let milligrams = |value: Option<f64>| value.map_or_else(String::new, short);

        let mut shown = Vec::new();
        let (mut passed, mut over) = (0, 0);
        let mut no_exposure = Vec::new();
        for change in &changes {
            let found = change_of(change);
            let limit = swab_limit(change);
            let of: Vec<&Row> = samples
                .iter()
                .filter(|row| names(&field(Some(row), "changeover"), change))
                .collect();
            let above = limit.map_or(0, |limit| {
                of.iter()
                    .filter_map(|row| corrected(row))
                    .filter(|value| *value > limit)
                    .count()
            });
            let verdict = match limit {
                None => Cell::Pill("no swab limit".to_owned(), Tone::Orange),
                Some(_) if of.is_empty() => Cell::Pill("no swabs".to_owned(), Tone::Orange),
                Some(_) if above > 0 => Cell::Pill("over the limit".to_owned(), Tone::Red),
                Some(_) => Cell::Pill("within".to_owned(), Tone::Green),
            };
            if limit.is_some() && !of.is_empty() {
                if above > 0 {
                    over += 1;
                } else {
                    passed += 1;
                }
            }
            if change.number("pde").is_none() {
                no_exposure.push(format!("{} {}", change.id, field(Some(change), "name")));
            }
            shown.push(TableRow {
                id: change.id.clone(),
                cells: vec![
                    Cell::Link(change.id.clone()),
                    Cell::text(field(Some(change), "name")),
                    Cell::text(field(Some(change), "cleaned")),
                    Cell::text(field(Some(change), "following")),
                    Cell::text(milligrams(found.health)),
                    Cell::text(milligrams(found.dose)),
                    Cell::text(milligrams(found.ten_ppm)),
                    Cell::text(milligrams(found.limit())),
                    Cell::text(milligrams(limit)),
                    Cell::text(of.len().to_string()),
                    Cell::text(above.to_string()),
                    verdict,
                ],
            });
        }
        page.kpis = vec![
            kpi("Changeovers", changes.len(), "with a limit", Tone::Blue),
            kpi("Within the limit", passed, "all swabs", Tone::Green),
            kpi(
                "Over the limit",
                over,
                "changeovers",
                if over > 0 { Tone::Red } else { Tone::Green },
            ),
        ];
        if !shown.is_empty() {
            page.tables.push(table(
                "Carryover allowed",
                &[
                    "ID",
                    "Equipment",
                    "Cleaned away",
                    "Next",
                    "From exposure, mg",
                    "From dose, mg",
                    "10 ppm, mg",
                    "Limit, mg",
                    "Per swab, µg",
                    "Swabs",
                    "Over",
                    "Verdict",
                ],
                shown,
            ));
        }
        if let Some(change) = picked {
            let limit = swab_limit(change);
            let of: Vec<TableRow> = samples
                .iter()
                .filter(|row| names(&field(Some(row), "changeover"), change))
                .map(|row| {
                    let value = corrected(row);
                    let verdict = match (value, limit) {
                        (Some(value), Some(limit)) if value > limit => {
                            Cell::Pill("over".to_owned(), Tone::Red)
                        }
                        (Some(_), Some(_)) => Cell::Pill("within".to_owned(), Tone::Green),
                        _ => Cell::text(""),
                    };
                    TableRow {
                        id: row.id.clone(),
                        cells: vec![
                            Cell::Link(row.id.clone()),
                            Cell::text(field(Some(row), "name")),
                            Cell::text(milligrams(row.number("found"))),
                            Cell::text(milligrams(row.number("recovery"))),
                            Cell::text(milligrams(value)),
                            Cell::text(milligrams(limit)),
                            verdict,
                        ],
                    }
                })
                .collect();
            if !of.is_empty() {
                page.tables.push(table(
                    &format!("Swabs: {}", field(Some(change), "name")),
                    &[
                        "ID",
                        "Position",
                        "Found, µg",
                        "Recovery, %",
                        "Corrected, µg",
                        "Limit, µg",
                        "Verdict",
                    ],
                    of,
                ));
            }
        }
        let unknown: Vec<String> = samples
            .iter()
            .filter(|row| {
                !changes
                    .iter()
                    .any(|change| names(&field(Some(row), "changeover"), change))
            })
            .map(|row| format!("{}: {}", row.id, field(Some(row), "name")))
            .collect();
        say(
            &mut page,
            "Swabs of a changeover that is not entered",
            unknown,
        );
        say(
            &mut page,
            "No permitted daily exposure: the limit rests on dose or 10 ppm alone",
            no_exposure,
        );
        if !changes.is_empty() {
            say(
                &mut page,
                "How it is counted",
                vec![
                    "Largest carryover into a batch of the next product: exposure x batch / largest daily dose; a thousandth of the smallest dose in the largest daily dose; 10 ppm of the batch. The lowest of those that can be worked out is the limit.".to_owned(),
                    "A swab may hold the share of the limit that falls on its area of the shared surface; what was found is divided by the swab recovery.".to_owned(),
                    "The permitted daily exposure is what a toxicological assessment says; it is entered, never worked out here.".to_owned(),
                ],
            );
        }
        Ok(page)
    }
}
