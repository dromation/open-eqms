//! The entries of the menu that are views over what is already recorded: finance and the cost of
//! quality, the matrices of competence and cover, the material balance, the control plan of the
//! product and the rest. Nothing is stored and nothing is entered here; every figure comes from
//! the records of the registers and of operations, quality and logistics.

use super::super::*;
use super::operations::{action, count, kpi, table};
use super::{by_id, field};
use crate::claims_model::CLAIM_TYPE;
use crate::evidence_model::VALIDATION_TYPE;
use crate::forecast::{checked, outlook, Expected, LEAST_VALUES};
use crate::instruction_model::TRAINING_TYPE;
use crate::operations_model::{DOWNTIME_TYPE, LOT_TYPE, MAINTENANCE_TYPE, SCRAP_TYPE, WASTE_TYPE};
use crate::quality_model::CONTROL_TYPE;
use crate::registers_model::register_of_slug;
use crate::spc_model::figure;
use crate::validation_model::VALIDATION_TEST_TYPE;
use crate::view_model::{
    Cell, Chart, ChartSeries, Finding, Page, PageAction, Table, TableRow, Tone,
};
use std::collections::BTreeSet;

/// The pages made here, in the order of the menu.
pub(super) const OVERVIEWS: [&str; 19] = [
    "communicationtimeline",
    "salesoverview",
    "researchknowledge",
    "preventivemaintenance",
    "productionmaintenance",
    "productcontrols",
    "validationtests",
    "qualificationmatrix",
    "coveragematrix",
    "materialbalance",
    "twincomparison",
    "aiprediction",
    "aioperations",
    "aimonitoring",
    "finance",
    "costofquality",
    "enterprisecapabilities",
    "enterpriseperformance",
    "contentapplicability",
];

/// How many skills the qualification matrix shows side by side.
const SKILLS: usize = 8;
/// The level from which a person can do something alone.
const ALONE: f64 = 3.0;
/// How many values are held back to see how a prediction would have done.
const HELD: usize = 3;

/// What a line through the earlier values of a characteristic said, and what came.
struct Held {
    id: String,
    expected: Expected,
    came: f64,
}

fn page(id: &str, title: &str, description: &str) -> Page {
    Page {
        id: id.to_owned(),
        title: title.to_owned(),
        description: description.to_owned(),
        actions: Vec::new(),
        kpis: Vec::new(),
        charts: Vec::new(),
        tables: Vec::new(),
        detail: None,
        findings: Vec::new(),
    }
}

fn find(page: &mut Page, title: &str, items: Vec<String>) {
    if !items.is_empty() {
        page.findings.push(Finding {
            title: title.to_owned(),
            items,
        });
    }
}

/// A row that stands for a record: its identity leads to it.
fn record(id: &str, cells: Vec<Cell>) -> TableRow {
    let mut all = vec![Cell::Link(id.to_owned())];
    all.extend(cells);
    TableRow {
        id: id.to_owned(),
        cells: all,
    }
}

/// A row that stands for a sum or a name, not for one record.
fn line(name: &str, cells: Vec<Cell>) -> TableRow {
    let mut all = vec![Cell::text(name)];
    all.extend(cells);
    TableRow {
        id: name.to_owned(),
        cells: all,
    }
}

/// The columns of a row from the fields of a record.
fn texts(row: &Row, names: &[&str]) -> Vec<Cell> {
    names
        .iter()
        .map(|name| Cell::text(field(Some(row), name).replace('_', " ")))
        .collect()
}

/// The conversation of each message, in the order of the messages: `#1`, `#2`, ... for those
/// that answer one another (by the Message-ID they name), numbered by their first message;
/// nothing for a message that stands alone.
fn threads(messages: &[Row]) -> Vec<String> {
    let mut parent: Vec<usize> = (0..messages.len()).collect();
    fn root(parent: &[usize], mut at: usize) -> usize {
        while parent[at] != at {
            at = parent[at];
        }
        at
    }
    let mut by_id: BTreeMap<String, usize> = BTreeMap::new();
    for (at, row) in messages.iter().enumerate() {
        let id = field(Some(row), "msgid");
        if !id.is_empty() {
            by_id.entry(id).or_insert(at);
        }
    }
    // Two answers to a message that was not brought in belong together too.
    let mut missing: BTreeMap<String, usize> = BTreeMap::new();
    for (at, row) in messages.iter().enumerate() {
        let answered = field(Some(row), "inreply");
        if answered.is_empty() {
            continue;
        }
        let other = match by_id.get(&answered) {
            Some(other) => *other,
            None => *missing.entry(answered).or_insert(at),
        };
        let (a, b) = (root(&parent, at), root(&parent, other));
        parent[a.max(b)] = a.min(b);
    }
    let roots = (0..messages.len())
        .map(|at| root(&parent, at))
        .collect::<Vec<_>>();
    let mut size: BTreeMap<usize, usize> = BTreeMap::new();
    for top in &roots {
        *size.entry(*top).or_default() += 1;
    }
    let numbers = size
        .iter()
        .filter(|(_, count)| **count > 1)
        .enumerate()
        .map(|(number, (top, _))| (*top, number + 1))
        .collect::<BTreeMap<_, _>>();
    roots
        .iter()
        .map(|top| {
            numbers
                .get(top)
                .map_or_else(String::new, |n| format!("#{n}"))
        })
        .collect()
}

fn listed(title: &str, columns: &[&str], rows: &[Row], names: &[&str]) -> Table {
    table(
        title,
        columns,
        rows.iter()
            .map(|row| record(&row.id, texts(row, names)))
            .collect(),
    )
}

fn sum(rows: &[Row], name: &str) -> f64 {
    rows.iter().filter_map(|row| row.number(name)).sum()
}

/// The sum of a number for each value of a field, in the order of the values.
fn sums(rows: &[Row], by: &str, number: &str) -> Vec<(String, f64)> {
    let mut sums = BTreeMap::<String, f64>::new();
    for row in rows {
        *sums.entry(field(Some(row), by)).or_default() += row.number(number).unwrap_or(0.0);
    }
    sums.into_iter().collect()
}

fn bar_chart(title: &str, labels: Vec<String>, series: Vec<(&str, Vec<f64>, Tone)>) -> Chart {
    Chart {
        title: title.to_owned(),
        points: Vec::new(),
        lines: Vec::new(),
        flagged: Vec::new(),
        bars: series
            .into_iter()
            .map(|(label, values, tone)| ChartSeries {
                label: label.to_owned(),
                values,
                tone,
            })
            .collect(),
        labels,
        forecast: Vec::new(),
        graph: None,
        across: Vec::new(),
    }
}

fn add(label: &str, slug: &str) -> PageAction {
    action(label, &format!("add-record {slug}"))
}

impl DemoApp {
    /// Whether the message with this Message-ID is in the register already.
    pub(crate) fn knows_message(&self, id: &str) -> bool {
        self.entries("communication")
            .is_ok_and(|messages| messages.iter().any(|row| field(Some(row), "msgid") == id))
    }

    /// The records of a register, in identity order.
    fn entries(&self, slug: &str) -> Result<Vec<Row>, String> {
        let register = register_of_slug(slug).ok_or_else(|| format!("{slug} is no register"))?;
        self.of_type(register.type_name)
    }

    fn of_type(&self, type_name: &str) -> Result<Vec<Row>, String> {
        let mut all = rows(&self.query_quality(type_name, None, None)?);
        all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        Ok(all)
    }

    /// The machines: assets that are not measuring equipment, with their names.
    fn machine_names(&self) -> Result<Vec<(String, String)>, String> {
        Ok(rows(&self.query_assets_where(None)?)
            .into_iter()
            .filter(|asset| asset.text("asset_class").as_deref() != Some("measuring_equipment"))
            .map(|asset| {
                let name = field(Some(&asset), "identity_label");
                (asset.id, name)
            })
            .collect())
    }

    pub(super) fn page_overview(&mut self, id: &str) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        match id {
            "researchknowledge" => self.overview_research(),
            "preventivemaintenance" => self.overview_preventive(),
            "productionmaintenance" => self.overview_production_maintenance(),
            "productcontrols" => self.overview_product_controls(),
            "validationtests" => self.overview_validation(),
            "qualificationmatrix" => self.overview_qualification(),
            "coveragematrix" => self.overview_coverage(),
            "materialbalance" => self.overview_material(),
            "twincomparison" => self.overview_twin(),
            "aiprediction" => self.overview_prediction(),
            "aioperations" => self.overview_alerts(),
            "aimonitoring" => self.overview_model_quality(),
            "communicationtimeline" => self.overview_communications(),
            "salesoverview" => self.overview_sales(),
            "finance" => self.overview_finance(),
            "costofquality" => self.overview_cost_of_quality(),
            "enterprisecapabilities" => self.overview_capabilities(),
            "enterpriseperformance" => self.overview_performance(),
            "contentapplicability" => self.overview_applicability(),
            other => Err(format!("{other} is no overview")),
        }
    }

    fn overview_research(&mut self) -> Result<Page, String> {
        let topics = self.entries("research-topic")?;
        let hypotheses = self.entries("hypothesis")?;
        let cases = self.entries("learning-case")?;
        let transfers = self.entries("knowledge-transfer")?;
        let mut page = page(
            "researchknowledge",
            "Research evidence & knowledge transfer",
            "What research has shown, what was learned from cases and what still has to be \
             handed over.",
        );
        page.actions = vec![
            add("New hypothesis", "hypothesis"),
            add("New knowledge transfer", "knowledge-transfer"),
        ];
        page.kpis = vec![
            kpi("Research topics", topics.len(), "", Tone::Blue),
            kpi("Hypotheses", hypotheses.len(), "", Tone::Blue),
            kpi("Learning cases", cases.len(), "", Tone::Green),
            kpi(
                "Handovers open",
                transfers
                    .iter()
                    .filter(|row| field(Some(row), "status") != "done")
                    .count(),
                "",
                Tone::Orange,
            ),
        ];
        page.tables = vec![
            listed(
                "Hypotheses",
                &["ID", "Hypothesis", "Experiment", "Observed", "Status"],
                &hypotheses,
                &["name", "experiment", "observed", "status"],
            ),
            listed(
                "Learning cases",
                &["ID", "Case", "Failure mode", "Cause", "Result"],
                &cases,
                &["title", "failure_mode", "cause", "result"],
            ),
            listed(
                "Knowledge to hand over",
                &[
                    "ID",
                    "Knowledge",
                    "Held by",
                    "Taken over by",
                    "Due",
                    "Status",
                ],
                &transfers,
                &["name", "holder", "successor", "due", "status"],
            ),
        ];
        find(
            &mut page,
            "knowledge with nobody named to take it over",
            transfers
                .iter()
                .filter(|row| field(Some(row), "successor").is_empty())
                .map(|row| format!("{} {}", row.id, field(Some(row), "name")))
                .collect(),
        );
        Ok(page)
    }

    fn overview_preventive(&mut self) -> Result<Page, String> {
        let records = self.of_type(MAINTENANCE_TYPE)?;
        let preventive = records
            .iter()
            .filter(|row| field(Some(row), "kind") == "preventive")
            .collect::<Vec<_>>();
        let machines = self.machine_names()?;
        let name_of = |id: &str| {
            machines
                .iter()
                .find(|(known, _)| known == id)
                .map_or_else(|| id.to_owned(), |(id, name)| format!("{id} {name}"))
        };
        let open = |row: &Row| {
            matches!(
                field(Some(row), "status").as_str(),
                "planned" | "in_progress"
            )
        };
        let mut page = page(
            "preventivemaintenance",
            "Preventive maintenance plans",
            "The preventive work planned and done on each machine, and when the next breakdown is \
             to be expected.",
        );
        page.actions = vec![action("New maintenance", "add-maintenance")];
        let without = machines
            .iter()
            .filter(|(id, _)| {
                !preventive
                    .iter()
                    .any(|row| field(Some(row), "machine") == *id && open(row))
            })
            .map(|(id, name)| format!("{id} {name}"))
            .collect::<Vec<_>>();
        page.kpis = vec![
            kpi("Preventive records", preventive.len(), "", Tone::Blue),
            kpi(
                "Still to be done",
                preventive.iter().filter(|row| open(row)).count(),
                "planned or running",
                Tone::Orange,
            ),
            kpi(
                "Machines without a plan",
                without.len(),
                "",
                if without.is_empty() {
                    Tone::Green
                } else {
                    Tone::Red
                },
            ),
        ];
        let mut planned = preventive.clone();
        planned.sort_by_key(|row| (field(Some(row), "planned"), row.id.clone()));
        page.tables = vec![table(
            "Preventive maintenance",
            &["ID", "Work", "Machine", "Planned", "Status"],
            planned
                .iter()
                .map(|row| {
                    record(
                        &row.id,
                        vec![
                            Cell::text(field(Some(row), "title")),
                            Cell::text(name_of(&field(Some(row), "machine"))),
                            Cell::text(field(Some(row), "planned")),
                            Cell::pill(field(Some(row), "status")),
                        ],
                    )
                })
                .collect(),
        )];
        let (expected, _) = self.breakdown_outlook()?;
        if !expected.is_empty() {
            page.tables.push(table(
                "When the next breakdown is to be expected",
                &[
                    "ID",
                    "Machine",
                    "Breakdowns",
                    "Days between",
                    "Last",
                    "Expected",
                    "Range",
                ],
                expected,
            ));
        }
        find(
            &mut page,
            "machines with no preventive maintenance planned",
            without,
        );
        Ok(page)
    }

    fn overview_production_maintenance(&mut self) -> Result<Page, String> {
        let records = self.of_type(MAINTENANCE_TYPE)?;
        let stops = self.of_type(DOWNTIME_TYPE)?;
        let spares = self.entries("spare-part")?;
        let machines = self.machine_names()?;
        let mut page = page(
            "productionmaintenance",
            "Production maintenance & autonomous care",
            "Each machine with its open work, its stops and its last finished care.",
        );
        page.actions = vec![
            action("Report downtime", "report-downtime"),
            add("New spare part", "spare-part"),
        ];
        let rows_of = machines
            .iter()
            .map(|(id, name)| {
                let on_it = |row: &&Row| field(Some(row), "machine") == *id;
                let mine = records.iter().filter(on_it).collect::<Vec<_>>();
                let minutes: f64 = stops
                    .iter()
                    .filter(on_it)
                    .filter_map(|row| row.number("minutes"))
                    .sum();
                let open = mine
                    .iter()
                    .filter(|row| {
                        matches!(
                            field(Some(row), "status").as_str(),
                            "planned" | "in_progress"
                        )
                    })
                    .count();
                let last = mine
                    .iter()
                    .filter(|row| field(Some(row), "status") == "completed")
                    .map(|row| field(Some(row), "planned"))
                    .max()
                    .unwrap_or_default();
                record(
                    id,
                    vec![
                        Cell::text(name.clone()),
                        Cell::text(open.to_string()),
                        Cell::text(count(minutes)),
                        Cell::text(if last.is_empty() {
                            "-".to_owned()
                        } else {
                            last
                        }),
                    ],
                )
            })
            .collect::<Vec<_>>();
        let low = spares
            .iter()
            .filter(|row| matches!((row.number("on_hand"), row.number("minimum")), (Some(have), Some(least)) if have < least))
            .map(|row| format!("{} {}", row.id, field(Some(row), "name")))
            .collect::<Vec<_>>();
        page.kpis = vec![
            kpi("Machines", machines.len(), "", Tone::Blue),
            kpi(
                "Minutes stopped",
                count(sum(&stops, "minutes")),
                "recorded",
                Tone::Orange,
            ),
            kpi(
                "Spare parts low",
                low.len(),
                "",
                if low.is_empty() {
                    Tone::Green
                } else {
                    Tone::Red
                },
            ),
        ];
        page.tables = vec![table(
            "Care of the machines",
            &[
                "ID",
                "Machine",
                "Open work",
                "Minutes stopped",
                "Last finished",
            ],
            rows_of,
        )];
        find(&mut page, "spare parts below the least to keep", low);
        Ok(page)
    }

    fn overview_product_controls(&mut self) -> Result<Page, String> {
        let assignments = self.of_type(ASSIGNMENT_TYPE)?;
        let characteristics = by_id(self.of_type(CHARACTERISTIC_TYPE)?);
        let subjects = by_id(self.of_type(SUBJECT_TYPE)?);
        let controls = self.of_type(CONTROL_TYPE)?;
        let values = self.numeric_values()?;
        let mut page = page(
            "productcontrols",
            "Product Control Plan",
            "Each characteristic of the product, what it has to be and how it is controlled.",
        );
        let (mut table_rows, mut uncontrolled) = (Vec::new(), Vec::new());
        for assignment in &assignments {
            let name = field(
                characteristics.get(&field(Some(assignment), "characteristic")),
                "name",
            );
            let element = field(subjects.get(&field(Some(assignment), "subject")), "name");
            let requirement = field(Some(assignment), "requirement");
            let mine = controls
                .iter()
                .filter(|control| field(Some(control), "assignment") == assignment.id)
                .map(|control| {
                    format!(
                        "{}, {} {}",
                        field(Some(control), "technique"),
                        field(Some(control), "sample_size"),
                        field(Some(control), "frequency")
                    )
                })
                .collect::<Vec<_>>();
            if mine.is_empty() && !requirement.is_empty() {
                uncontrolled.push(format!("{} {element}: {name}", assignment.id));
            }
            let latest = values
                .get(&assignment.id)
                .and_then(|values| values.last())
                .map_or_else(|| "-".to_owned(), |value| figure(*value));
            table_rows.push(record(
                &assignment.id,
                vec![
                    Cell::text(element),
                    Cell::text(name),
                    Cell::text(requirement),
                    Cell::text(if mine.is_empty() {
                        "-".to_owned()
                    } else {
                        mine.join("; ")
                    }),
                    Cell::text(latest),
                ],
            ));
        }
        page.kpis = vec![
            kpi("Characteristics", table_rows.len(), "", Tone::Blue),
            kpi("Controls", controls.len(), "", Tone::Green),
            kpi(
                "Without control",
                uncontrolled.len(),
                "required but not controlled",
                if uncontrolled.is_empty() {
                    Tone::Green
                } else {
                    Tone::Red
                },
            ),
        ];
        page.tables = vec![table(
            "Product Control Plan",
            &[
                "ID",
                "Element",
                "Characteristic",
                "Requirement",
                "Control",
                "Latest",
            ],
            table_rows,
        )];
        find(
            &mut page,
            "required characteristics with no control",
            uncontrolled,
        );
        Ok(page)
    }

    fn overview_validation(&mut self) -> Result<Page, String> {
        let tests = self.of_type(VALIDATION_TEST_TYPE)?;
        let verdicts = self.of_type(VALIDATION_TYPE)?;
        let mut page = page(
            "validationtests",
            "Validations & Tests overview",
            "The test plans, validation plans and checks together, with what failed.",
        );
        page.actions = vec![
            add("New validation plan", "validation-plan"),
            add("New test plan", "test-plan"),
        ];
        let mut all = Vec::new();
        let mut failed = Vec::new();
        let mut parts = Vec::new();
        for (kind, slug, state) in [
            ("validation plan", "validation-plan", "status"),
            ("test plan", "test-plan", "status"),
            ("verification record", "verification-record", "outcome"),
            ("development check", "development-check", "outcome"),
        ] {
            let found = self.entries(slug)?;
            parts.push((kind, found.len()));
            for row in &found {
                let name = field(Some(row), "name");
                if field(Some(row), state) == "failed" {
                    failed.push(format!("{} {name}", row.id));
                }
                all.push(record(
                    &row.id,
                    vec![
                        Cell::text(kind),
                        Cell::text(name),
                        Cell::pill(field(Some(row), state).replace('_', " ")),
                    ],
                ));
            }
        }
        failed.extend(
            verdicts
                .iter()
                .filter(|row| field(Some(row), "result") == "not_effective")
                .map(|row| format!("{} action not effective", row.id)),
        );
        page.kpis = vec![
            kpi("Validation tests", tests.len(), "with stages", Tone::Blue),
            kpi("Plans", parts[0].1 + parts[1].1, "", Tone::Blue),
            kpi(
                "Records and checks",
                parts[2].1 + parts[3].1,
                "",
                Tone::Green,
            ),
            kpi(
                "Failed",
                failed.len(),
                "",
                if failed.is_empty() {
                    Tone::Green
                } else {
                    Tone::Red
                },
            ),
        ];
        page.tables = vec![
            listed(
                "Validation tests",
                &["ID", "Test", "Kind", "Responsible", "Due"],
                &tests,
                &["name", "kind", "owner", "due"],
            ),
            table("Plans and records", &["ID", "What", "Name", "State"], all),
        ];
        find(&mut page, "failed or not effective", failed);
        Ok(page)
    }

    fn overview_qualification(&mut self) -> Result<Page, String> {
        let ratings = self.entries("skill")?;
        let certificates = self.entries("certification")?;
        let trainings = self.of_type(TRAINING_TYPE)?;
        let people = ratings
            .iter()
            .chain(&certificates)
            .map(|row| field(Some(row), "name"))
            .chain(trainings.iter().map(|row| field(Some(row), "person")))
            .filter(|name| !name.is_empty())
            .collect::<BTreeSet<_>>();
        let skills = ratings
            .iter()
            .map(|row| field(Some(row), "skill"))
            .collect::<BTreeSet<_>>();
        let shown = skills.iter().take(SKILLS).collect::<Vec<_>>();
        let mut page = page(
            "qualificationmatrix",
            "Qualification & authorization matrix",
            "Who can do what (0-4), who has passed an assessment and who was trained.",
        );
        page.actions = vec![
            add("New skill rating", "skill"),
            add("New certification", "certification"),
        ];
        let mut columns = vec!["Person"];
        columns.extend(shown.iter().map(|skill| skill.as_str()));
        columns.extend(["Passed", "Trainings"]);
        let table_rows = people
            .iter()
            .map(|person| {
                let mine = |row: &&Row| field(Some(row), "name") == *person;
                // The latest rating of a skill is the one that holds.
                let mut cells = shown
                    .iter()
                    .map(|skill| {
                        Cell::text(
                            ratings
                                .iter()
                                .filter(mine)
                                .filter(|row| field(Some(row), "skill") == **skill)
                                .filter_map(|row| row.number("level"))
                                .next_back()
                                .map_or_else(|| "-".to_owned(), |level| level.to_string()),
                        )
                    })
                    .collect::<Vec<_>>();
                let passed = certificates
                    .iter()
                    .filter(mine)
                    .filter(|row| field(Some(row), "result") == "passed")
                    .count();
                let trained = trainings
                    .iter()
                    .filter(|row| field(Some(row), "person") == *person)
                    .count();
                cells.push(Cell::text(passed.to_string()));
                cells.push(Cell::text(trained.to_string()));
                line(person, cells)
            })
            .collect::<Vec<_>>();
        page.kpis = vec![
            kpi("People", people.len(), "", Tone::Blue),
            kpi("Skills", skills.len(), "", Tone::Blue),
            kpi("Assessments", certificates.len(), "", Tone::Green),
        ];
        if skills.len() > SKILLS {
            find(
                &mut page,
                "skills not shown side by side here (see the skills matrix)",
                skills.iter().skip(SKILLS).cloned().collect(),
            );
        }
        page.tables = vec![table("Qualification matrix", &columns, table_rows)];
        Ok(page)
    }

    fn overview_coverage(&mut self) -> Result<Page, String> {
        let ratings = self.entries("skill")?;
        let employees = self.entries("employee")?;
        let roles = self.entries("role")?;
        let shift_of = employees
            .iter()
            .map(|row| (field(Some(row), "name"), field(Some(row), "shift")))
            .collect::<BTreeMap<_, _>>();
        let shifts = shift_of
            .values()
            .filter(|shift| !shift.is_empty())
            .cloned()
            .collect::<BTreeSet<_>>();
        // The latest rating of a person for a skill is the one that holds.
        let mut levels = BTreeMap::new();
        for row in &ratings {
            levels.insert(
                (field(Some(row), "skill"), field(Some(row), "name")),
                row.number("level").unwrap_or(0.0),
            );
        }
        let skills = levels
            .keys()
            .map(|(skill, _)| skill.clone())
            .collect::<BTreeSet<_>>();
        let mut page = page(
            "coveragematrix",
            "Shift, substitution & coverage matrix",
            "For each skill, how many people can do it alone, in each shift, and where one \
             absence stops the work.",
        );
        page.actions = vec![
            add("New employee", "employee"),
            add("New skill rating", "skill"),
        ];
        let mut columns = vec!["Skill"];
        columns.extend(shifts.iter().map(String::as_str));
        columns.extend(["Can do it alone", "Still learning"]);
        let (mut table_rows, mut single, mut uncovered) = (Vec::new(), Vec::new(), Vec::new());
        for skill in &skills {
            let mine = levels
                .iter()
                .filter(|((known, _), _)| known == skill)
                .collect::<Vec<_>>();
            let alone = mine
                .iter()
                .filter(|(_, level)| **level >= ALONE)
                .map(|((_, person), _)| person)
                .collect::<Vec<_>>();
            let mut cells = Vec::new();
            for shift in &shifts {
                let there = alone
                    .iter()
                    .filter(|person| shift_of.get(person.as_str()) == Some(shift))
                    .count();
                if there == 0 {
                    uncovered.push(format!("{skill}: nobody in shift {shift}"));
                }
                cells.push(Cell::text(there.to_string()));
            }
            if alone.len() < 2 {
                single.push(format!("{skill}: {} can do it alone", alone.len()));
            }
            cells.push(Cell::text(alone.len().to_string()));
            cells.push(Cell::text((mine.len() - alone.len()).to_string()));
            table_rows.push(line(skill, cells));
        }
        let no_deputy = roles
            .iter()
            .filter(|row| field(Some(row), "deputy").is_empty())
            .map(|row| format!("{} {}", row.id, field(Some(row), "name")))
            .collect::<Vec<_>>();
        page.kpis = vec![
            kpi("Skills", skills.len(), "", Tone::Blue),
            kpi(
                "On one person or none",
                single.len(),
                "",
                if single.is_empty() {
                    Tone::Green
                } else {
                    Tone::Red
                },
            ),
            kpi("Roles without a deputy", no_deputy.len(), "", Tone::Orange),
        ];
        page.tables = vec![table("Cover", &columns, table_rows)];
        find(
            &mut page,
            "skills one absence would leave without anybody",
            single,
        );
        find(
            &mut page,
            "shifts with nobody who can do it alone",
            uncovered,
        );
        find(&mut page, "roles with no deputy", no_deputy);
        Ok(page)
    }

    fn overview_material(&mut self) -> Result<Page, String> {
        let lots = self.of_type(LOT_TYPE)?;
        let scrap = self.of_type(SCRAP_TYPE)?;
        let waste = self.of_type(WASTE_TYPE)?;
        let returns = self.entries("return")?;
        let mut materials = BTreeMap::<String, (f64, f64)>::new();
        for lot in &lots {
            let entry = materials.entry(field(Some(lot), "title")).or_default();
            entry.0 += lot.number("quantity").unwrap_or(0.0);
            entry.1 += lot.number("remaining").unwrap_or(0.0);
        }
        let by_disposition = sums(&waste, "disposition", "mass_kg");
        let kept: f64 = by_disposition
            .iter()
            .filter(|(disposition, _)| disposition == "reuse" || disposition == "rework")
            .map(|(_, kg)| kg)
            .sum();
        let mass = sum(&waste, "mass_kg");
        let mut page = page(
            "materialbalance",
            "Material balance, reuse & recycling",
            "What came in, what was used and where the rest went. Pieces and kilograms are not \
             turned into each other.",
        );
        page.kpis = vec![
            kpi("Materials in lots", materials.len(), "", Tone::Blue),
            kpi(
                "Pieces of scrap",
                count(sum(&scrap, "quantity")),
                "",
                Tone::Orange,
            ),
            kpi(
                "Kilograms recorded",
                count(mass),
                "of scrap with a mass",
                Tone::Blue,
            ),
            kpi(
                "Kilograms kept in use",
                count(kept),
                "reuse and rework",
                Tone::Green,
            ),
        ];
        page.tables = vec![
            table(
                "Material received and issued",
                &["Material", "Received", "Issued", "In stock"],
                materials
                    .iter()
                    .map(|(name, (received, left))| {
                        line(
                            name,
                            vec![
                                Cell::text(count(*received)),
                                Cell::text(count(received - left)),
                                Cell::text(count(*left)),
                            ],
                        )
                    })
                    .collect(),
            ),
            table(
                "Where the mass went",
                &["Disposition", "Kilograms"],
                by_disposition
                    .iter()
                    .map(|(disposition, kg)| line(disposition, vec![Cell::text(count(*kg))]))
                    .collect(),
            ),
            listed(
                "Returned goods",
                &[
                    "ID",
                    "Return",
                    "Product",
                    "Quantity",
                    "Disposition",
                    "Status",
                ],
                &returns,
                &["name", "product", "quantity", "disposition", "status"],
            ),
        ];
        if !by_disposition.is_empty() {
            let (labels, values): (Vec<_>, Vec<_>) = by_disposition.into_iter().unzip();
            page.charts.push(bar_chart(
                "Kilograms by disposition",
                labels,
                vec![("Kilograms", values, Tone::Blue)],
            ));
        }
        Ok(page)
    }

    /// For each characteristic with enough values: what a line through all but the latest few
    /// would have said, and what came.
    fn held_back(&mut self) -> Result<Vec<Held>, String> {
        let mut found = Vec::new();
        for (id, values) in self.numeric_values()? {
            if values.len() < LEAST_VALUES + HELD {
                continue;
            }
            let Some(earlier) = outlook(&values[..values.len() - HELD], HELD) else {
                continue;
            };
            let expected = earlier.ahead[HELD - 1];
            let came = values[values.len() - 1];
            found.push(Held { id, expected, came });
        }
        Ok(found)
    }

    /// The characteristic and element of an assignment, in words.
    fn assignment_names(&self) -> Result<BTreeMap<String, (String, String)>, String> {
        let characteristics = by_id(self.of_type(CHARACTERISTIC_TYPE)?);
        let subjects = by_id(self.of_type(SUBJECT_TYPE)?);
        Ok(self
            .of_type(ASSIGNMENT_TYPE)?
            .iter()
            .map(|row| {
                (
                    row.id.clone(),
                    (
                        field(
                            characteristics.get(&field(Some(row), "characteristic")),
                            "name",
                        ),
                        field(subjects.get(&field(Some(row), "subject")), "name"),
                    ),
                )
            })
            .collect())
    }

    fn overview_twin(&mut self) -> Result<Page, String> {
        let scenarios = self.entries("twin-scenario")?;
        let names = self.assignment_names()?;
        let mut page = page(
            "twincomparison",
            "Observed vs predicted state",
            "What the twins' scenarios expected against what was seen, and how a line through \
             earlier values would have predicted the latest ones.",
        );
        page.actions = vec![add("New twin scenario", "twin-scenario")];
        let mut missed = Vec::new();
        let compared = self
            .held_back()?
            .into_iter()
            .map(|Held { id, expected, came }| {
                let (low, high) = (expected.low, expected.high);
                let (name, element) = names.get(&id).cloned().unwrap_or_default();
                let inside = came >= low - 1e-9 && came <= high + 1e-9;
                if !inside {
                    missed.push(format!("{id} {element}: {name}"));
                }
                record(
                    &id,
                    vec![
                        Cell::text(name),
                        Cell::text(element),
                        Cell::text(figure(expected.value)),
                        Cell::text(format!("{} to {}", figure(low), figure(high))),
                        Cell::text(figure(came)),
                        if inside {
                            Cell::Pill("as predicted".to_owned(), Tone::Green)
                        } else {
                            Cell::Pill("different".to_owned(), Tone::Red)
                        },
                    ],
                )
            })
            .collect::<Vec<_>>();
        page.kpis = vec![
            kpi("Scenarios", scenarios.len(), "", Tone::Blue),
            kpi("Compared", compared.len(), "characteristics", Tone::Blue),
            kpi(
                "Different",
                missed.len(),
                "outside the predicted range",
                if missed.is_empty() {
                    Tone::Green
                } else {
                    Tone::Red
                },
            ),
        ];
        page.tables = vec![
            listed(
                "Scenarios of the twins",
                &["ID", "Scenario", "Expected", "Observed", "Status"],
                &scenarios,
                &["name", "expected", "observed", "status"],
            ),
            table(
                "Predicted and observed",
                &[
                    "ID",
                    "Characteristic",
                    "Element",
                    "Predicted",
                    "Range",
                    "Observed",
                    "Verdict",
                ],
                compared,
            ),
        ];
        find(&mut page, "observed outside the predicted range", missed);
        Ok(page)
    }

    fn overview_prediction(&mut self) -> Result<Page, String> {
        let names = self.assignment_names()?;
        let mut page = page(
            "aiprediction",
            "Predictive analyses & uncertainty",
            "The next value of each characteristic with how wide the uncertainty is. It is \
             arithmetic on the records; an external AI may read it, nothing here is decided by one.",
        );
        let mut rows_of = Vec::new();
        for (id, values) in self.numeric_values()? {
            if values.len() < LEAST_VALUES {
                continue;
            }
            let Some(found) = outlook(&values, 1) else {
                continue;
            };
            let next = found.ahead[0];
            let (name, element) = names.get(&id).cloned().unwrap_or_default();
            rows_of.push(record(
                &id,
                vec![
                    Cell::text(name),
                    Cell::text(element),
                    Cell::text(figure(next.value)),
                    Cell::text(format!("{} to {}", figure(next.low), figure(next.high))),
                    Cell::text(figure(next.high - next.low)),
                    Cell::text(values.len().to_string()),
                ],
            ));
        }
        page.kpis = vec![kpi(
            "Predicted",
            rows_of.len(),
            "characteristics with 8 values or more",
            Tone::Blue,
        )];
        page.tables = vec![table(
            "The next value",
            &[
                "ID",
                "Characteristic",
                "Element",
                "Expected",
                "Range",
                "Width",
                "Values",
            ],
            rows_of,
        )];
        let (expected, _) = self.breakdown_outlook()?;
        if !expected.is_empty() {
            page.tables.push(table(
                "The next breakdown",
                &[
                    "ID",
                    "Machine",
                    "Breakdowns",
                    "Days between",
                    "Last",
                    "Expected",
                    "Range",
                ],
                expected,
            ));
        }
        Ok(page)
    }

    fn overview_alerts(&mut self) -> Result<Page, String> {
        let mut alerts = Vec::new();
        let mut titles = Vec::new();
        for (slug, state, value, why) in [
            ("sensor", "status", "faulty", "the sensor is faulty"),
            ("signal", "quality", "bad", "the signal cannot be trusted"),
            (
                "ai-proposal",
                "status",
                "proposed",
                "a proposal waits for a decision",
            ),
            ("safety-event", "status", "open", "a safety event is open"),
            ("nonconformity", "status", "open", "a nonconformity is open"),
            ("supply-risk", "status", "open", "a supply risk is open"),
            ("shipment", "status", "problem", "a shipment has a problem"),
        ] {
            for row in self.entries(slug)? {
                if field(Some(&row), state) != value {
                    continue;
                }
                let name = field(Some(&row), "name");
                titles.push(format!("{} {name}: {why}", row.id));
                alerts.push(record(&row.id, vec![Cell::text(name), Cell::text(why)]));
            }
        }
        let mut page = page(
            "aioperations",
            "Operations overview & alerts",
            "Everything that is waiting for somebody, gathered from the records.",
        );
        page.kpis = vec![kpi(
            "Alerts",
            alerts.len(),
            "",
            if alerts.is_empty() {
                Tone::Green
            } else {
                Tone::Orange
            },
        )];
        page.tables = vec![table(
            "Waiting for somebody",
            &["ID", "What", "Why"],
            alerts,
        )];
        find(&mut page, "waiting for somebody", titles);
        Ok(page)
    }

    fn overview_model_quality(&mut self) -> Result<Page, String> {
        let names = self.assignment_names()?;
        let proposals = self.entries("ai-proposal")?;
        let drafts = self.entries("ai-draft")?;
        let mut page = page(
            "aimonitoring",
            "Model quality, drift & feedback",
            "How often the predictions held on values they had not seen, and what people did with \
             what an AI proposed.",
        );
        let (mut rows_of, mut drifting) = (Vec::new(), Vec::new());
        let (mut inside_all, mut of_all) = (0, 0);
        for (id, values) in self.numeric_values()? {
            let Some((inside, of)) = checked(&values) else {
                continue;
            };
            inside_all += inside;
            of_all += of;
            let (name, element) = names.get(&id).cloned().unwrap_or_default();
            if inside < of {
                drifting.push(format!("{id} {element}: {name}"));
            }
            rows_of.push(record(
                &id,
                vec![
                    Cell::text(name),
                    Cell::text(element),
                    Cell::text(format!("{inside} of {of}")),
                ],
            ));
        }
        let decided = |wanted: &str| {
            proposals
                .iter()
                .chain(&drafts)
                .filter(|row| field(Some(row), "status") == wanted)
                .count()
        };
        page.kpis = vec![
            kpi(
                "Predictions that held",
                format!("{inside_all} of {of_all}"),
                "values inside the range",
                Tone::Blue,
            ),
            kpi(
                "Accepted or done",
                decided("accepted") + decided("approved") + decided("done"),
                "proposals and drafts",
                Tone::Green,
            ),
            kpi("Rejected", decided("rejected"), "", Tone::Orange),
        ];
        page.tables = vec![table(
            "Predictions against later values",
            &["ID", "Characteristic", "Element", "Inside the range"],
            rows_of,
        )];
        find(
            &mut page,
            "characteristics whose latest values left the predicted range",
            drifting,
        );
        Ok(page)
    }

    fn overview_finance(&mut self) -> Result<Page, String> {
        let budgets = self.entries("budget")?;
        let investments = self.entries("investment")?;
        let costs = self.entries("cost-entry")?;
        let investors = self.entries("investor")?;
        let mut page = page(
            "finance",
            "Finance overview",
            "Budgets against what was spent, investments and the recorded costs.",
        );
        page.actions = vec![
            add("New budget line", "budget"),
            add("New investment", "investment"),
            add("New cost entry", "cost-entry"),
            add("New investor", "investor"),
        ];
        let (planned, actual) = (sum(&budgets, "budgeted"), sum(&budgets, "actual"));
        page.kpis = vec![
            kpi("Planned", count(planned), "all budget lines", Tone::Blue),
            kpi(
                "Spent",
                count(actual),
                "",
                if actual > planned {
                    Tone::Red
                } else {
                    Tone::Green
                },
            ),
            kpi(
                "Investments",
                count(sum(&investments, "amount")),
                "",
                Tone::Blue,
            ),
            kpi(
                "Costs recorded",
                count(sum(&costs, "amount")),
                "",
                Tone::Orange,
            ),
            kpi(
                "Funding committed",
                count(sum(&investors, "committed")),
                &format!("of {} asked", count(sum(&investors, "amount"))),
                Tone::Green,
            ),
        ];
        let by_period = sums(&budgets, "period", "budgeted");
        if !by_period.is_empty() {
            let spent = sums(&budgets, "period", "actual");
            let (labels, values): (Vec<_>, Vec<_>) = by_period.into_iter().unzip();
            page.charts.push(bar_chart(
                "Budget by period",
                labels,
                vec![
                    ("Planned", values, Tone::Blue),
                    (
                        "Spent",
                        spent.into_iter().map(|(_, value)| value).collect(),
                        Tone::Orange,
                    ),
                ],
            ));
        }
        page.tables = vec![
            listed(
                "Budgets and forecasts",
                &["ID", "Line", "Period", "Kind", "Planned", "Actual"],
                &budgets,
                &["name", "period", "kind", "budgeted", "actual"],
            ),
            listed(
                "Investments",
                &["ID", "Investment", "Amount", "Saving a year", "Status"],
                &investments,
                &["name", "amount", "saving", "status"],
            ),
            listed(
                "Investors and funding",
                &[
                    "ID",
                    "Investor",
                    "Kind",
                    "Round",
                    "Asked",
                    "Committed",
                    "Status",
                ],
                &investors,
                &["name", "kind", "round", "amount", "committed", "status"],
            ),
        ];
        find(
            &mut page,
            "budget lines spent over the plan",
            budgets
                .iter()
                .filter(|row| matches!((row.number("actual"), row.number("budgeted")), (Some(spent), Some(plan)) if spent > plan))
                .map(|row| format!("{} {}", row.id, field(Some(row), "name")))
                .collect(),
        );
        Ok(page)
    }

    /// What was written and said, in the order it happened, and what each record has been
    /// told of: the messages brought in from files and the notes, by day and time (UTC). A
    /// message belongs to a record only where it names the record's identity.
    fn overview_communications(&mut self) -> Result<Page, String> {
        let mut messages = self.entries("communication")?;
        let when = |row: &Row| (field(Some(row), "date"), field(Some(row), "time"));
        messages.sort_by(|a, b| {
            when(a)
                .cmp(&when(b))
                .then_with(|| crate::ids::in_order(&a.id, &b.id))
        });
        let mut named: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for row in &messages {
            for id in field(Some(row), "about").split_whitespace() {
                named.entry(id.to_owned()).or_default().push(when(row));
            }
        }
        let known = |id: &str| self.quality_objects.contains_key(&ObjectId::new(id));
        let threads = threads(&messages);
        let mut page = page(
            "communicationtimeline",
            "Communication timeline",
            "What was written and said, in the order it happened, and which records it names. \
             Bring mail in from files with the Container menu (Import e-mail); a message belongs \
             to a record only where it names its identity.",
        );
        page.actions = vec![
            add("New note", "communication"),
            action("Status of the message", "page communications"),
        ];
        let silent = messages
            .iter()
            .filter(|row| field(Some(row), "about").is_empty())
            .count();
        page.kpis = vec![
            kpi("Messages", messages.len(), "in the register", Tone::Blue),
            kpi("Records named", named.len(), "at least once", Tone::Blue),
            kpi(
                "Naming no record",
                silent,
                "not tied to any record",
                if silent == 0 {
                    Tone::Green
                } else {
                    Tone::Orange
                },
            ),
            kpi(
                "With attachments",
                messages
                    .iter()
                    .filter(|row| !field(Some(row), "attachments").is_empty())
                    .count(),
                "",
                Tone::Blue,
            ),
        ];
        page.kpis.push(kpi(
            "Conversations",
            threads
                .iter()
                .filter(|label| !label.is_empty())
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            "messages that answer one another",
            Tone::Blue,
        ));
        page.tables = vec![
            table(
                "In the order it happened",
                &[
                    "ID",
                    "Day",
                    "Time (UTC)",
                    "Kind",
                    "From",
                    "Message",
                    "Conversation",
                    "Names",
                    "Attachments",
                ],
                messages
                    .iter()
                    .zip(&threads)
                    .map(|(row, thread)| {
                        // As written: a name with an underscore keeps it.
                        let written = |name: &str| Cell::text(field(Some(row), name));
                        let mut cells = ["date", "time", "kind", "from", "name"]
                            .map(written)
                            .to_vec();
                        cells.push(Cell::text(thread.clone()));
                        cells.extend(["about", "attachments"].map(written));
                        record(&row.id, cells)
                    })
                    .collect(),
            ),
            table(
                "What each record was told of",
                &["Record", "Messages", "First", "Last"],
                named
                    .iter()
                    .map(|(id, times)| {
                        let first = times.iter().min().cloned().unwrap_or_default();
                        let last = times.iter().max().cloned().unwrap_or_default();
                        TableRow {
                            id: id.clone(),
                            cells: vec![
                                if known(id) {
                                    Cell::Link(id.clone())
                                } else {
                                    Cell::text(format!("{id} (not in this application)"))
                                },
                                Cell::text(times.len().to_string()),
                                Cell::text(format!("{} {}", first.0, first.1)),
                                Cell::text(format!("{} {}", last.0, last.1)),
                            ],
                        }
                    })
                    .collect(),
            ),
        ];
        find(
            &mut page,
            "records named in a message that this application does not have",
            named.keys().filter(|id| !known(id)).cloned().collect(),
        );
        Ok(page)
    }

    /// The way from a prospect to a won order: what is open, what it is worth, what was won.
    /// Everything is counted from the records of the prospects, leads and quotations.
    fn overview_sales(&mut self) -> Result<Page, String> {
        const STAGES: [&str; 5] = ["new", "qualified", "offered", "won", "lost"];
        let leads = self.entries("lead")?;
        let prospects = self.entries("prospect")?;
        let quotations = self.entries("quotation")?;
        let status = |row: &Row| field(Some(row), "status");
        let is_open = |row: &Row| !matches!(status(row).as_str(), "won" | "lost");
        let waiting = |row: &Row| !matches!(status(row).as_str(), "converted" | "not_interested");
        let mut page = page(
            "salesoverview",
            "Sales overview",
            "From a prospect to an order: who may buy, what is on offer, what it is worth and what was won.",
        );
        page.actions = vec![
            add("New prospect", "prospect"),
            action("Make a customer", "convert-prospect"),
            add("New lead", "lead"),
            action("Status of the lead", "set-record-status lead"),
            add("New quotation", "quotation"),
            action("Customers", "page customers"),
        ];
        let value_of = |wanted: &dyn Fn(&Row) -> bool| {
            leads
                .iter()
                .filter(|row| wanted(row))
                .filter_map(|row| row.number("value"))
                .sum::<f64>()
        };
        let (won, lost) = (
            leads.iter().filter(|row| status(row) == "won").count(),
            leads.iter().filter(|row| status(row) == "lost").count(),
        );
        let rate = if won + lost == 0 {
            "-".to_owned()
        } else {
            format!("{:.0}%", won as f64 / (won + lost) as f64 * 100.0)
        };
        page.kpis = vec![
            kpi(
                "Prospects",
                prospects.iter().filter(|row| waiting(row)).count(),
                "not yet customers",
                Tone::Blue,
            ),
            kpi(
                "Open leads",
                leads.iter().filter(|row| is_open(row)).count(),
                &format!("worth {}", count(value_of(&|row| is_open(row)))),
                Tone::Blue,
            ),
            kpi(
                "Won",
                won,
                &format!("worth {}", count(value_of(&|row| status(row) == "won"))),
                Tone::Green,
            ),
            kpi(
                "Share won",
                rate,
                "of the leads decided",
                if won >= lost {
                    Tone::Green
                } else {
                    Tone::Orange
                },
            ),
            kpi(
                "Quotations open",
                quotations.iter().filter(|row| is_open(row)).count(),
                "",
                Tone::Orange,
            ),
        ];
        if !leads.is_empty() {
            page.charts.push(bar_chart(
                "Value of the leads by stage",
                STAGES.iter().map(|stage| stage.to_string()).collect(),
                vec![(
                    "Value",
                    STAGES
                        .iter()
                        .map(|stage| value_of(&|row| status(row) == *stage))
                        .collect(),
                    Tone::Blue,
                )],
            ));
        }
        page.tables = vec![
            listed(
                "Prospects",
                &[
                    "ID",
                    "Company",
                    "Source",
                    "Next step",
                    "Next contact",
                    "Status",
                ],
                &prospects,
                &["name", "source", "step", "next", "status"],
            ),
            listed(
                "Leads",
                &[
                    "ID",
                    "Opportunity",
                    "Customer",
                    "Value",
                    "Responsible",
                    "Status",
                ],
                &leads,
                &["name", "customer", "value", "owner", "status"],
            ),
            listed(
                "Quotations",
                &[
                    "ID",
                    "Request",
                    "Customer",
                    "Price",
                    "Feasibility",
                    "Status",
                ],
                &quotations,
                &["name", "customer", "price", "feasibility", "status"],
            ),
        ];
        find(
            &mut page,
            "prospects with no next contact date",
            prospects
                .iter()
                .filter(|row| waiting(row) && field(Some(row), "next").is_empty())
                .map(|row| format!("{} {}", row.id, field(Some(row), "name")))
                .collect(),
        );
        find(
            &mut page,
            "open leads with nobody responsible",
            leads
                .iter()
                .filter(|row| is_open(row) && field(Some(row), "owner").is_empty())
                .map(|row| format!("{} {}", row.id, field(Some(row), "name")))
                .collect(),
        );
        Ok(page)
    }

    fn overview_cost_of_quality(&mut self) -> Result<Page, String> {
        let costs = self.entries("cost-entry")?;
        let claims = self.of_type(CLAIM_TYPE)?;
        let scrap = self.of_type(SCRAP_TYPE)?;
        let mut by_category = sums(&costs, "category", "amount")
            .into_iter()
            .collect::<BTreeMap<_, _>>();
        let from_claims = sum(&claims, "value");
        if from_claims > 0.0 {
            *by_category
                .entry("external_failure".to_owned())
                .or_default() += from_claims;
        }
        let amount = |category: &str| by_category.get(category).copied().unwrap_or(0.0);
        let poor = amount("internal_failure") + amount("external_failure");
        let good = amount("appraisal") + amount("prevention");
        let all = poor + good + amount("other");
        let mut page = page(
            "costofquality",
            "Cost of quality & of poor quality",
            "Recorded cost entries and the value of the claims. Scrap is shown in pieces: no price \
             is guessed for it.",
        );
        page.actions = vec![add("New cost entry", "cost-entry")];
        page.kpis = vec![
            kpi(
                "Poor quality",
                count(poor),
                "internal and external failures",
                Tone::Red,
            ),
            kpi(
                "Good quality",
                count(good),
                "appraisal and prevention",
                Tone::Green,
            ),
            kpi(
                "From claims",
                count(from_claims),
                "value of the claims",
                Tone::Orange,
            ),
            kpi(
                "Pieces of scrap",
                count(sum(&scrap, "quantity")),
                "",
                Tone::Orange,
            ),
        ];
        let rows_of = by_category
            .iter()
            .map(|(category, value)| {
                line(
                    &category.replace('_', " "),
                    vec![
                        Cell::text(count(*value)),
                        Cell::text(super::operations::percent(*value, all)),
                    ],
                )
            })
            .collect::<Vec<_>>();
        if !by_category.is_empty() {
            page.charts.push(bar_chart(
                "Cost by category",
                by_category
                    .keys()
                    .map(|key| key.replace('_', " "))
                    .collect(),
                vec![(
                    "Amount",
                    by_category.values().copied().collect(),
                    Tone::Blue,
                )],
            ));
        }
        page.tables = vec![
            table("By category", &["Category", "Amount", "Share"], rows_of),
            listed(
                "Cost entries",
                &["ID", "Cost", "Date", "Category", "Amount", "Area"],
                &costs,
                &["name", "date", "category", "amount", "area"],
            ),
        ];
        Ok(page)
    }

    fn overview_capabilities(&mut self) -> Result<Page, String> {
        let processes = self.entries("business-process")?;
        let entities = self.entries("legal-entity")?;
        let plants = self.entries("plant")?;
        let mut page = page(
            "enterprisecapabilities",
            "Capabilities & cross-site processes",
            "The processes of the organisation, its entities and its plants side by side.",
        );
        page.actions = vec![
            add("New business process", "business-process"),
            add("New entity", "legal-entity"),
            add("New plant", "plant"),
        ];
        page.kpis = vec![
            kpi("Processes", processes.len(), "", Tone::Blue),
            kpi("Entities", entities.len(), "", Tone::Blue),
            kpi("Plants", plants.len(), "", Tone::Green),
        ];
        page.tables = vec![
            listed(
                "Processes",
                &["ID", "Process", "Kind", "Responsible", "Indicator"],
                &processes,
                &["name", "kind", "owner", "indicator"],
            ),
            listed(
                "Plants",
                &["ID", "Plant", "Country", "Products", "Status"],
                &plants,
                &["name", "country", "products", "status"],
            ),
        ];
        find(
            &mut page,
            "processes with no owner",
            processes
                .iter()
                .filter(|row| field(Some(row), "owner").is_empty())
                .map(|row| format!("{} {}", row.id, field(Some(row), "name")))
                .collect(),
        );
        Ok(page)
    }

    fn overview_performance(&mut self) -> Result<Page, String> {
        let objectives = self.entries("objective")?;
        let budgets = self.entries("budget")?;
        let costs = self.entries("cost-entry")?;
        let scenarios = self.entries("emergency-scenario")?;
        let drills = self.entries("emergency-drill")?;
        let mut page = page(
            "enterpriseperformance",
            "Performance, cost & continuity",
            "The objectives, what the work costs and whether the emergencies have been practised.",
        );
        page.actions = vec![add("New objective", "objective")];
        let achieved = objectives
            .iter()
            .filter(|row| field(Some(row), "status") == "achieved")
            .count();
        page.kpis = vec![
            kpi(
                "Objectives achieved",
                format!("{achieved} of {}", objectives.len()),
                "",
                Tone::Green,
            ),
            kpi(
                "Spent",
                count(sum(&budgets, "actual")),
                "of the budgets",
                Tone::Blue,
            ),
            kpi(
                "Costs recorded",
                count(sum(&costs, "amount")),
                "",
                Tone::Orange,
            ),
        ];
        page.tables = vec![listed(
            "Objectives",
            &[
                "ID",
                "Objective",
                "Perspective",
                "Target",
                "Current",
                "Status",
            ],
            &objectives,
            &["name", "perspective", "target", "current", "status"],
        )];
        find(
            &mut page,
            "emergencies never practised",
            scenarios
                .iter()
                .filter(|scenario| {
                    !drills
                        .iter()
                        .any(|drill| field(Some(drill), "scenario") == scenario.id)
                })
                .map(|row| format!("{} {}", row.id, field(Some(row), "name")))
                .collect(),
        );
        Ok(page)
    }

    fn overview_applicability(&mut self) -> Result<Page, String> {
        let releases = self.entries("content-release")?;
        let templates = self.entries("template")?;
        let mut page = page(
            "contentapplicability",
            "Content applicability & local variants",
            "Which shared content applies where, and in which revision.",
        );
        page.actions = vec![
            add("New content release", "content-release"),
            add("New template", "template"),
        ];
        page.kpis = vec![
            kpi("Releases", releases.len(), "", Tone::Blue),
            kpi("Templates", templates.len(), "", Tone::Blue),
        ];
        page.tables = vec![
            listed(
                "Releases and where they apply",
                &["ID", "Content", "Revision", "Sites", "Status"],
                &releases,
                &["name", "revision", "sites", "status"],
            ),
            listed(
                "Templates and libraries",
                &["ID", "Template", "Kind", "Revision", "Status"],
                &templates,
                &["name", "kind", "revision", "status"],
            ),
        ];
        find(
            &mut page,
            "released with no site named",
            releases
                .iter()
                .filter(|row| {
                    field(Some(row), "status") != "draft" && field(Some(row), "sites").is_empty()
                })
                .map(|row| format!("{} {}", row.id, field(Some(row), "name")))
                .collect(),
        );
        Ok(page)
    }
}
