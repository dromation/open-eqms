//! The page `resilience`: where one absence stops the work (PRS-000 Sections 23 and 24): a
//! skill, a know-how, a supplier or a machine that stands alone, and what can be seen in the
//! practice of the organization. Only counts over records; no person is rated and nothing is
//! said about why people act as they do.

use super::super::*;
use super::operations::table;
use super::{field, rows};
use crate::operations_model::{LOT_ISSUE_TYPE, LOT_TYPE, PRODUCTION_ORDER_TYPE};
use crate::view_model::{Cell, Finding, Kpi, Page, PageAction, TableRow, Tone};

/// The level of a skill from which a person can do something alone (as in the coverage matrix).
const ALONE: f64 = 3.0;

/// One thing that is needed, and what there is to do it with.
struct Need {
    name: String,
    /// What can do it: people, suppliers or machines.
    with: Vec<String>,
    /// What else is known, such as who is learning.
    note: String,
}

fn state_of(count: usize) -> Cell {
    match count {
        0 => Cell::Pill("nothing".to_owned(), Tone::Red),
        1 => Cell::Pill("only one".to_owned(), Tone::Orange),
        _ => Cell::Pill("covered".to_owned(), Tone::Green),
    }
}

fn need_rows(needs: &[Need]) -> Vec<TableRow> {
    let mut sorted: Vec<&Need> = needs.iter().collect();
    // What stands alone first.
    sorted.sort_by(|a, b| a.with.len().cmp(&b.with.len()).then(a.name.cmp(&b.name)));
    sorted
        .into_iter()
        .map(|need| TableRow {
            id: String::new(),
            cells: vec![
                Cell::text(&need.name),
                Cell::text(need.with.join(", ")),
                state_of(need.with.len()),
                Cell::text(&need.note),
            ],
        })
        .collect()
}

fn covered(needs: &[Need], label: &str, foot: &str) -> Kpi {
    let two = needs.iter().filter(|need| need.with.len() >= 2).count();
    Kpi {
        label: label.to_owned(),
        value: format!("{two} of {}", needs.len()),
        foot: foot.to_owned(),
        tone: if needs.is_empty() {
            Tone::Blue
        } else if two == needs.len() {
            Tone::Green
        } else {
            Tone::Orange
        },
    }
}

impl DemoApp {
    pub(super) fn page_resilience(&mut self) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let register = |app: &Self, slug: &str| -> Result<Vec<Row>, String> {
            let register = crate::registers_model::register_of_slug(slug)
                .ok_or_else(|| format!("{slug} is no register"))?;
            let mut all = rows(&app.query_quality(register.type_name, None, None)?);
            all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
            Ok(all)
        };
        let value = |row: &Row, name: &str| field(Some(row), name).trim().to_owned();

        // Skills: the latest rating of a person holds.
        let mut levels = BTreeMap::new();
        for row in register(self, "skill")? {
            levels.insert(
                (value(&row, "skill"), value(&row, "name")),
                row.number("level").unwrap_or(0.0),
            );
        }
        let skill_names: BTreeSet<String> = levels.keys().map(|(skill, _)| skill.clone()).collect();
        let skills: Vec<Need> = skill_names
            .into_iter()
            .map(|skill| {
                let people = |alone: bool| -> Vec<String> {
                    levels
                        .iter()
                        .filter(|((known, _), level)| {
                            *known == skill && (**level >= ALONE) == alone && **level > 0.0
                        })
                        .map(|((_, person), _)| person.clone())
                        .collect()
                };
                let learning = people(false);
                Need {
                    with: people(true),
                    note: if learning.is_empty() {
                        "nobody is learning it".to_owned()
                    } else {
                        format!("learning: {}", learning.join(", "))
                    },
                    name: skill,
                }
            })
            .collect();

        // Know-how: who can apply it, through the skill it takes.
        let know_how: Vec<Need> = register(self, "know-how")?
            .iter()
            .filter(|row| value(row, "status") != "superseded")
            .map(|row| {
                let skill = value(row, "skill").to_lowercase();
                let with = skills
                    .iter()
                    .find(|need| need.name.to_lowercase() == skill)
                    .map_or_else(Vec::new, |need| need.with.clone());
                Need {
                    name: format!("{} {}", row.id, value(row, "name")),
                    with,
                    note: if skill.is_empty() {
                        "no skill named".to_owned()
                    } else {
                        format!("skill: {}", value(row, "skill"))
                    },
                }
            })
            .collect();

        // Materials: the suppliers they were ordered from that are not blocked.
        let suppliers = register(self, "supplier")?;
        let mut sources: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut blocked: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for order in register(self, "purchase-order")? {
            if value(&order, "status") == "cancelled" || value(&order, "material").is_empty() {
                continue;
            }
            let material = value(&order, "material");
            sources.entry(material.clone()).or_default();
            let supplier = value(&order, "supplier");
            let Some(found) = suppliers.iter().find(|row| row.id == supplier) else {
                continue;
            };
            let name = value(found, "name");
            if value(found, "status") == "blocked" {
                blocked.entry(material).or_default().insert(name);
            } else {
                sources.entry(material).or_default().insert(name);
            }
        }
        let materials: Vec<Need> = sources
            .into_iter()
            .map(|(material, with)| Need {
                note: blocked.get(&material).map_or_else(String::new, |names| {
                    let names: Vec<&str> = names.iter().map(String::as_str).collect();
                    format!("blocked: {}", names.join(", "))
                }),
                with: with.into_iter().collect(),
                name: material,
            })
            .collect();

        // Products: the machines they have been planned on.
        let machine_names: BTreeMap<String, String> = rows(&self.query_assets_where(None)?)
            .into_iter()
            .map(|asset| {
                let name = field(Some(&asset), "identity_label");
                (asset.id, name)
            })
            .collect();
        let mut made_on: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let orders = rows(&self.query_quality(PRODUCTION_ORDER_TYPE, None, None)?);
        for order in &orders {
            if value(order, "status") == "cancelled" {
                continue;
            }
            let machines = made_on.entry(value(order, "product")).or_default();
            let machine = value(order, "machine");
            if !machine.is_empty() {
                machines.insert(machine_names.get(&machine).cloned().unwrap_or(machine));
            }
        }
        let products: Vec<Need> = made_on
            .into_iter()
            .filter(|(product, _)| !product.is_empty())
            .map(|(product, machines)| Need {
                name: product,
                with: machines.into_iter().collect(),
                note: "machines it has been planned on".to_owned(),
            })
            .collect();

        // What can be seen in the practice.
        let mut observed: Vec<(&str, String, usize)> = Vec::new();
        let roles = register(self, "role")?;
        for (kind, name) in [
            ("Role without a deputy", "deputy"),
            ("Role without written responsibilities", "responsibilities"),
        ] {
            let without: Vec<String> = roles
                .iter()
                .filter(|row| value(row, name).is_empty())
                .map(|row| value(row, "name"))
                .collect();
            if !without.is_empty() {
                observed.push((kind, without.join(", "), without.len()));
            }
        }
        let lots = rows(&self.query_quality(LOT_TYPE, None, None)?);
        let mut deviations: BTreeMap<String, usize> = BTreeMap::new();
        for issue in rows(&self.query_quality(LOT_ISSUE_TYPE, None, None)?) {
            if value(&issue, "deviation").is_empty() {
                continue;
            }
            let lot = value(&issue, "lot");
            if let Some(lot) = lots.iter().find(|one| one.id == lot) {
                *deviations.entry(value(lot, "title")).or_default() += 1;
            }
        }
        for (material, count) in deviations.into_iter().filter(|(_, count)| *count > 1) {
            observed.push(("Deviation from first in, first out, again", material, count));
        }
        let mut repeated: BTreeMap<String, (String, usize)> = BTreeMap::new();
        for row in register(self, "nonconformity")? {
            let name = value(&row, "name");
            let entry = repeated.entry(name.to_lowercase()).or_insert((name, 0));
            entry.1 += 1;
        }
        for (name, count) in repeated.into_values().filter(|(_, count)| *count > 1) {
            observed.push(("The same nonconformity again", name, count));
        }
        for (kind, slug) in [
            ("Training still to be done", "training-need"),
            ("Knowledge still to be handed over", "knowledge-transfer"),
        ] {
            let open: Vec<String> = register(self, slug)?
                .iter()
                .filter(|row| !matches!(value(row, "status").as_str(), "done" | "cancelled"))
                .map(|row| value(row, "name"))
                .collect();
            if !open.is_empty() {
                observed.push((kind, open.join(", "), open.len()));
            }
        }

        let add = |label: &str, slug: &str| PageAction {
            label: label.to_owned(),
            command: format!("add-record {slug}"),
        };
        let mut page = Page {
            id: "resilience".to_owned(),
            title: "Resilience".to_owned(),
            description: "Where one absence stops the work: skills, know-how, suppliers and \
                          machines that stand alone, and what shows in the practice."
                .to_owned(),
            actions: vec![
                add("New skill rating", "skill"),
                add("New training need", "training-need"),
                add("New knowledge transfer", "knowledge-transfer"),
            ],
            kpis: vec![
                covered(&skills, "Skills", "two can do it alone"),
                covered(&know_how, "Know-how", "two can apply it"),
                covered(&materials, "Materials", "two suppliers"),
                covered(&products, "Products", "two machines"),
                Kpi {
                    label: "Observed".to_owned(),
                    value: observed.len().to_string(),
                    foot: "things in the practice".to_owned(),
                    tone: if observed.is_empty() {
                        Tone::Green
                    } else {
                        Tone::Orange
                    },
                },
            ],
            charts: Vec::new(),
            tables: Vec::new(),
            detail: None,
            findings: Vec::new(),
        };
        for (title, what, with, needs) in [
            ("Skills", "Skill", "Can do it alone", &skills),
            ("Know-how", "Know-how", "Can apply it", &know_how),
            (
                "Materials and their suppliers",
                "Material",
                "Suppliers",
                &materials,
            ),
            (
                "Products and their machines",
                "Product",
                "Machines",
                &products,
            ),
        ] {
            if !needs.is_empty() {
                page.tables.push(table(
                    title,
                    &[what, with, "State", "Note"],
                    need_rows(needs),
                ));
            }
        }
        if !observed.is_empty() {
            page.tables.push(table(
                "What shows in the practice",
                &["What", "Which", "How many"],
                observed
                    .iter()
                    .map(|(kind, which, count)| TableRow {
                        id: String::new(),
                        cells: vec![
                            Cell::text(*kind),
                            Cell::text(which),
                            Cell::text(count.to_string()),
                        ],
                    })
                    .collect(),
            ));
        }
        page.findings.push(Finding {
            title: "How it is counted".to_owned(),
            items: vec![
                "A skill: people whose latest rating is 3 (alone) or 4 (teaches). Know-how: the people of the skill it names.".to_owned(),
                "A material: suppliers of its purchase orders that are not cancelled, without blocked ones. A product: machines of its production orders.".to_owned(),
                "These are records about the organization, not judgements about people.".to_owned(),
            ],
        });
        Ok(page)
    }
}
