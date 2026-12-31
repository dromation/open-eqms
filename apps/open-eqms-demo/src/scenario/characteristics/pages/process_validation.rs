//! The page `processvalidation` (PRS-000 Section 40.5): its register of processes, and where
//! each stands in the three stages of process validation: the critical attributes and
//! parameters named (design), the qualification batches passed one after another, and what the
//! recorded values of the named characteristics say since (continued verification). Nothing is
//! stored; whether a process is validated is decided by a person.

use super::super::*;
use super::field;
use super::operations::table;
use crate::spc_model::{
    capability, control_chart, figure, parse_requirement, preliminary, signals, ChartKind,
    CAPABLE_PPK, LEAST_VALUES,
};
use crate::view_model::{Cell, Finding, Page, TableRow, Tone};

/// Qualification batches asked for when the process says none: the customary three, which is a
/// convention and not a figure a regulation fixes.
const BATCHES: f64 = 3.0;

fn folded(said: &str) -> String {
    said.trim().to_lowercase()
}

/// The batches passed one after another up to the latest decided one.
fn passed_in_a_row(batches: &[&Row]) -> usize {
    let mut decided: Vec<&&Row> = batches
        .iter()
        .filter(|row| matches!(field(Some(row), "outcome").as_str(), "passed" | "failed"))
        .collect();
    // Stable: of one day the order of entry stays.
    decided.sort_by_key(|row| field(Some(row), "date"));
    decided
        .iter()
        .rev()
        .take_while(|row| field(Some(row), "outcome") == "passed")
        .count()
}

/// The values of one characteristic at one place.
struct Measured {
    assignment: String,
    characteristic: String,
    characteristic_name: String,
    place: String,
    requirement: String,
    values: Vec<f64>,
}

impl Measured {
    /// Whether the text names it: the assignment, the characteristic by id or by name.
    fn named(&self, said: &str) -> bool {
        let said = said.trim();
        !said.is_empty()
            && (said == self.assignment
                || said == self.characteristic
                || folded(said) == folded(&self.characteristic_name))
    }
}

/// What the values of a characteristic show.
struct Verified {
    cpk: Option<f64>,
    outside: usize,
    signals: usize,
    reading: Cell,
    /// In trouble, or only too few values to say; neither when it is in control.
    bad: bool,
    few: bool,
}

fn verified(measured: &Measured, least: f64) -> Verified {
    let limits = parse_requirement(&measured.requirement);
    let values = &measured.values;
    let outside = values
        .iter()
        .filter(|value| {
            limits.lower.is_some_and(|lower| **value < lower)
                || limits.upper.is_some_and(|upper| **value > upper)
        })
        .count();
    let chart = control_chart(values, ChartKind::Individuals);
    let signals = chart.as_ref().map_or(0, |chart| {
        signals(&chart.points, chart.centre, chart.upper, chart.lower).len()
    });
    let cpk = chart.as_ref().and_then(|chart| {
        capability(values, (chart.upper - chart.centre) / 3.0, limits).and_then(|found| found.cpk)
    });
    let few = chart
        .as_ref()
        .is_none_or(|chart| preliminary(chart).is_some());
    let (said, tone, bad) = if outside > 0 {
        ("outside limits", Tone::Red, true)
    } else if signals > 0 {
        ("out of control", Tone::Orange, true)
    } else if cpk.is_some_and(|cpk| cpk < least) {
        ("not capable", Tone::Orange, true)
    } else if few {
        ("too few values", Tone::Orange, false)
    } else if cpk.is_none() {
        ("in control, no limits", Tone::Blue, false)
    } else {
        ("in control", Tone::Green, false)
    };
    Verified {
        cpk,
        outside,
        signals,
        reading: Cell::Pill(said.to_owned(), tone),
        few: !bad && few,
        bad,
    }
}

impl DemoApp {
    fn measured_characteristics(&self) -> Result<Vec<Measured>, String> {
        let by_id = |type_name: &str| -> Result<BTreeMap<String, Row>, String> {
            Ok(rows(&self.query_quality(type_name, None, None)?)
                .into_iter()
                .map(|row| (row.id.clone(), row))
                .collect())
        };
        let assignments = by_id(ASSIGNMENT_TYPE)?;
        let characteristics = by_id(CHARACTERISTIC_TYPE)?;
        let subjects = by_id(SUBJECT_TYPE)?;
        Ok(self
            .numeric_values()?
            .into_iter()
            .filter_map(|(id, values)| {
                let assignment = assignments.get(&id)?;
                let characteristic = assignment.text("characteristic")?;
                let subject = subjects.get(&assignment.text("subject")?);
                Some(Measured {
                    characteristic_name: field(characteristics.get(&characteristic), "name"),
                    place: field(subject, "name"),
                    requirement: field(Some(assignment), "requirement"),
                    assignment: id,
                    characteristic,
                    values,
                })
            })
            .collect())
    }

    pub(super) fn page_process_validation(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut page = self.page_register("processvalidation", select)?;
        let mut processes = rows(&self.query_quality("registry.validated_process", None, None)?);
        if processes.is_empty() {
            return Ok(page);
        }
        processes.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let mut parameters = rows(&self.query_quality("registry.process_parameter", None, None)?);
        parameters.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let mut batches = rows(&self.query_quality("registry.qualification_batch", None, None)?);
        batches.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let measured = self.measured_characteristics()?;

        let (mut stands, mut critical) = (Vec::new(), Vec::new());
        let (mut early, mut unmeasured) = (Vec::new(), Vec::new());
        for process in &processes {
            let name = field(Some(process), "name");
            let status = field(Some(process), "status");
            let of_it = |row: &&Row| field(Some(row), "process") == process.id;
            let named: Vec<&Row> = parameters.iter().filter(of_it).collect();
            let count = |kind: &str| {
                named
                    .iter()
                    .filter(|row| field(Some(row), "kind") == kind)
                    .count()
            };
            let (attributes, settings) = (count("quality_attribute"), count("process_parameter"));
            let asked = process
                .number("batches")
                .filter(|value| *value >= 1.0)
                .unwrap_or(BATCHES) as usize;
            let in_a_row = passed_in_a_row(&batches.iter().filter(of_it).collect::<Vec<_>>());
            let least = process.number("cpk").unwrap_or(CAPABLE_PPK);

            let (mut followed, mut bad, mut few) = (0usize, 0usize, 0usize);
            for parameter in &named {
                let said = field(Some(parameter), "characteristic");
                let found: Vec<&Measured> =
                    measured.iter().filter(|one| one.named(&said)).collect();
                let title = field(Some(parameter), "name");
                let kind = field(Some(parameter), "kind").replace('_', " ");
                if found.is_empty() {
                    if !said.trim().is_empty() {
                        unmeasured.push(format!("{name}, {title}: {said}"));
                    }
                    critical.push(TableRow {
                        id: process.id.clone(),
                        cells: vec![
                            Cell::text(&name),
                            Cell::text(title),
                            Cell::text(kind),
                            Cell::text(""),
                            Cell::text(""),
                            Cell::text(""),
                            Cell::text(""),
                            Cell::text(""),
                            Cell::Pill("no values".to_owned(), Tone::Blue),
                        ],
                    });
                    continue;
                }
                for one in found {
                    let result = verified(one, least);
                    followed += 1;
                    bad += usize::from(result.bad);
                    few += usize::from(result.few);
                    critical.push(TableRow {
                        id: process.id.clone(),
                        cells: vec![
                            Cell::text(&name),
                            Cell::text(format!("{title} ({})", one.place)),
                            Cell::text(&kind),
                            Cell::text(&one.requirement),
                            Cell::text(one.values.len().to_string()),
                            Cell::text(result.cpk.map(figure).unwrap_or_default()),
                            Cell::text(result.outside.to_string()),
                            Cell::text(result.signals.to_string()),
                            result.reading,
                        ],
                    });
                }
            }

            let design = attributes > 0 && settings > 0;
            let qualified = in_a_row >= asked;
            let state = if status == "retired" {
                Cell::Pill("retired".to_owned(), Tone::Blue)
            } else if !design {
                Cell::Pill("design: name what is critical".to_owned(), Tone::Orange)
            } else if !qualified {
                Cell::Pill(
                    format!("qualification: {in_a_row} of {asked}"),
                    Tone::Orange,
                )
            } else if followed == 0 {
                Cell::Pill("no values to verify".to_owned(), Tone::Orange)
            } else if bad > 0 {
                Cell::Pill(format!("look at {bad} of {followed}"), Tone::Red)
            } else if few > 0 {
                Cell::Pill("more values needed".to_owned(), Tone::Orange)
            } else {
                Cell::Pill("verified".to_owned(), Tone::Green)
            };
            if status == "verification" && !(design && qualified) {
                early.push(name.clone());
            }
            stands.push(TableRow {
                id: process.id.clone(),
                cells: vec![
                    Cell::Link(process.id.clone()),
                    Cell::text(&name),
                    Cell::text(&status),
                    Cell::text(format!("attributes: {attributes}, parameters: {settings}")),
                    Cell::text(format!("{in_a_row} of {asked} in a row")),
                    Cell::text(if followed == 0 {
                        "no values".to_owned()
                    } else {
                        format!("{} of {followed} in control", followed - bad - few)
                    }),
                    state,
                ],
            });
        }
        page.tables.push(table(
            "Where each process stands",
            &[
                "ID",
                "Process",
                "Stage set",
                "Design",
                "Qualification",
                "Verification",
                "State",
            ],
            stands,
        ));
        if !critical.is_empty() {
            page.tables.push(table(
                "Critical attributes and parameters",
                &[
                    "Process",
                    "Name",
                    "Kind",
                    "Requirement",
                    "Values",
                    "Cpk",
                    "Outside",
                    "Signals",
                    "Reading",
                ],
                critical,
            ));
        }
        for (title, items) in [
            (
                "Set to verification before design and qualification are complete",
                early,
            ),
            ("Characteristic named and no values recorded", unmeasured),
        ] {
            if !items.is_empty() {
                page.findings.push(Finding {
                    title: title.to_owned(),
                    items,
                });
            }
        }
        page.findings.push(Finding {
            title: "How it is read".to_owned(),
            items: vec![
                "Design: at least one critical quality attribute and one process parameter. Qualification: batches passed one after another up to the latest decided one, three unless the process says otherwise.".to_owned(),
                format!("Verification: all recorded values of the named characteristic, qualification ones included, on an individuals chart; Cpk at least {CAPABLE_PPK} unless the process says otherwise, and {LEAST_VALUES} values before it counts, as on the SPC pages. A parameter without a characteristic is not followed."),
                "These are the program's defaults, not the text of a regulation: your quality function decides what is enough.".to_owned(),
            ],
        });
        Ok(page)
    }
}
