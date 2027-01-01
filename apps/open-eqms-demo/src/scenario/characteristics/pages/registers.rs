//! The pages of the FMEA registers (`registers_model`), all made from the table of the registers.

use super::super::*;
use super::operations::{action, kpi, table};
use super::register_insights;
use super::{field, rows};
use crate::registers_model::{register_of_page, register_of_slug, Register, RegisterKind};
use crate::view_model::TableRow;
use crate::view_model::{Cell, DetailPanel, Finding, Page, Tone};

/// Fields of the menu registers that hold sentences: they are read in the detail, not in a column.
const LONG: &[&str] = &[
    "goal",
    "description",
    "objective",
    "findings",
    "response",
    "requirements",
    "risks",
    "note",
    "background",
    "current",
    "target",
    "analysis",
    "countermeasures",
    "follow_up",
    "responsibilities",
    "authority",
    "checklist",
    "courses",
    "participants",
    "inputs",
    "outputs",
    "suppliers",
    "customers",
    "resources",
    "methods",
    "steps",
    "experiment",
    "expected",
    "observed",
    "restrictions",
    "assumption",
    "reason",
    "impact",
    "proposal",
    "constraint",
    "acceptance",
    "requirement",
    "root_cause",
    "action",
    "measure",
    "condition",
    "fallback",
    "recovery",
    "recipe",
    "evidence",
    "use_when",
];

fn pretty(text: String) -> String {
    text.replace('_', " ")
}

impl DemoApp {
    pub fn page_register(&mut self, page: &str, select: Option<&str>) -> Result<Page, String> {
        let register = register_of_page(page).ok_or_else(|| format!("{page} is not a register"))?;
        self.ensure_metadata_registered()?;
        let mut all = rows(&self.query_quality(register.type_name, None, None)?);
        all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        // The name of what a reference points to, with its identity.
        let mut named = BTreeMap::new();
        for item in register.fields {
            if let RegisterKind::Record(slug) = item.kind {
                let target = register_of_slug(slug).ok_or("unknown register")?;
                for row in rows(&self.query_quality(target.type_name, None, None)?) {
                    let name = field(Some(&row), target.primary);
                    named.insert(row.id.clone(), format!("{} {name}", row.id));
                }
            }
        }
        let show = |row: &Row, name: &str, kind: RegisterKind| -> Cell {
            match kind {
                RegisterKind::Record(_) => {
                    let id = field(Some(row), name);
                    Cell::text(named.get(&id).cloned().unwrap_or(id))
                }
                RegisterKind::Number(..) => Cell::text(
                    row.number(name)
                        .map_or(String::new(), |number| number.to_string()),
                ),
                RegisterKind::Choice(_) => Cell::text(pretty(field(Some(row), name))),
                RegisterKind::Text => Cell::text(field(Some(row), name)),
            }
        };
        let detail = match select.or_else(|| all.first().map(|row| row.id.as_str())) {
            Some(id) => {
                let row = all
                    .iter()
                    .find(|row| row.id == id)
                    .ok_or_else(|| format!("{id} is not a {}", register.singular))?;
                let mut fields = vec![(
                    register.primary_label.to_owned(),
                    Cell::text(field(Some(row), register.primary)),
                )];
                for item in register.fields {
                    fields.push((item.label.to_owned(), show(row, item.name, item.kind)));
                }
                if !register.statuses.is_empty() {
                    fields.push(("Status".to_owned(), Cell::pill(field(Some(row), "status"))));
                }
                Some(DetailPanel {
                    title: format!("{} {id}", capital(register.singular)),
                    fields,
                })
            }
            None => None,
        };
        let mut actions = vec![action(
            register.new_label,
            &format!("add-record {}", register.slug),
        )];
        if !register.statuses.is_empty() {
            actions.push(action(
                register.status_label,
                &format!("set-record-status {}", register.slug),
            ));
        }
        // A classification is not corrected: a new one is entered.
        if !all.is_empty() && register.type_name != super::super::MARK_TYPE {
            actions.push(action(
                crate::registers_model::CORRECT_LABEL,
                &format!("set-record {}", register.slug),
            ));
        }
        if register.slug == "prospect" {
            actions.push(action("Make a customer", "convert-prospect"));
        }
        // The documents that leave the company, for the record shown in the detail.
        if let Some(id) = select.or_else(|| all.first().map(|row| row.id.as_str())) {
            for (label, kind) in match register.slug {
                "supplier" => &[
                    ("Request for quotation", "rfq"),
                    ("Questionnaire", "questionnaire"),
                ][..],
                "quotation" => &[("Make quotation", "quotation")][..],
                _ => &[][..],
            } {
                actions.push(action(label, &format!("make-outgoing {kind} {id}")));
            }
        }
        let mut kpis = vec![kpi(register.title, all.len(), "all", Tone::Blue)];
        for (index, status) in register.statuses.iter().take(3).enumerate() {
            let count = all
                .iter()
                .filter(|row| field(Some(row), "status") == *status)
                .count();
            kpis.push(kpi(
                &capital(&pretty((*status).to_owned())),
                count,
                "",
                [Tone::Green, Tone::Orange, Tone::Blue][index],
            ));
        }
        // The table: the name, the fields that fit (the long texts stay in the detail), the status.
        let from_menu = register_insights::is_menu_register(register);
        let mut shown = register
            .fields
            .iter()
            .filter(|item| {
                if from_menu {
                    !LONG.contains(&item.name)
                } else {
                    !matches!(item.kind, RegisterKind::Text) || item.required
                }
            })
            .take(5)
            .collect::<Vec<_>>();
        if shown.len() < 2 {
            shown.extend(
                register
                    .fields
                    .iter()
                    .filter(|item| matches!(item.kind, RegisterKind::Text) && !item.required)
                    .take(2 - shown.len()),
            );
        }
        let mut columns = vec!["ID", register.primary_label];
        // The shape of a date belongs to the form, not to the head of a column.
        columns.extend(
            shown
                .iter()
                .map(|item| item.label.trim_end_matches(" (YYYY-MM-DD)")),
        );
        if !register.statuses.is_empty() {
            columns.push("Status");
        }
        let table_rows = all
            .iter()
            .map(|row| {
                let mut cells = vec![
                    Cell::Link(row.id.clone()),
                    Cell::text(field(Some(row), register.primary)),
                ];
                cells.extend(shown.iter().map(|item| show(row, item.name, item.kind)));
                if !register.statuses.is_empty() {
                    cells.push(Cell::pill(field(Some(row), "status")));
                }
                TableRow {
                    id: row.id.clone(),
                    cells,
                }
            })
            .collect();
        let mut result = Page {
            id: register.page.to_owned(),
            title: register.title.to_owned(),
            description: register.description.to_owned(),
            actions,
            kpis,
            charts: Vec::new(),
            tables: vec![table(register.title, &columns, table_rows)],
            detail,
            findings: Vec::new(),
        };
        if all.is_empty() {
            result.findings.push(Finding {
                title: format!("no {} yet: use {}", register.singular, register.new_label),
                items: Vec::new(),
            });
        }
        if from_menu {
            register_insights::add(register, &all, &mut result);
            match register.slug {
                "market" => self.market_gaps(&all, &mut result)?,
                "profile-use" => self.cutting(&all, &mut result)?,
                "criticality" => self.criticality_classes(&all, &mut result)?,
                "process-map" => sipoc_of(&all, select, &named, &mut result),
                _ => {}
            }
        } else {
            self.register_findings(register, &all, &mut result);
        }
        Ok(result)
    }

    /// What the records of one register say that a person should look at.
    fn register_findings(&self, register: &Register, all: &[Row], page: &mut Page) {
        let label = |row: &Row| format!("{} {}", row.id, field(Some(row), register.primary));
        let mut find = |title: &str, items: Vec<String>| {
            if !items.is_empty() {
                page.findings.push(Finding {
                    title: title.to_owned(),
                    items,
                });
            }
        };
        match register.slug {
            "requirement-gap" => {
                find(
                    "severe requirement gaps (severity 8 or more) still open",
                    all.iter()
                        .filter(|row| {
                            field(Some(row), "status") == "open"
                                && row.number("severity").unwrap_or(0.0) >= 8.0
                        })
                        .map(label)
                        .collect(),
                );
                find(
                    "gaps marked converted with no software characteristic named",
                    all.iter()
                        .filter(|row| {
                            field(Some(row), "status") == "converted"
                                && field(Some(row), "linked_characteristic").is_empty()
                        })
                        .map(label)
                        .collect(),
                );
            }
            "software-characteristic" => find(
                "active characteristics with no way of verifying them",
                all.iter()
                    .filter(|row| {
                        field(Some(row), "status") == "active"
                            && field(Some(row), "verification").is_empty()
                    })
                    .map(label)
                    .collect(),
            ),
            "review" => find("planned reviews (by their due date)", {
                let mut planned = all
                    .iter()
                    .filter(|row| field(Some(row), "status") == "planned")
                    .map(|row| (field(Some(row), "due"), label(row)))
                    .collect::<Vec<_>>();
                planned.sort();
                planned
                    .into_iter()
                    .map(|(due, name)| format!("{due}  {name}"))
                    .collect()
            }),
            "p-diagram" => find(
                "parameter diagrams with no ideal function or error states",
                all.iter()
                    .filter(|row| {
                        field(Some(row), "ideal_function").is_empty()
                            || field(Some(row), "error_states").is_empty()
                    })
                    .map(label)
                    .collect(),
            ),
            _ => {}
        }
    }
}

fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

/// The SIPOC drawn for the picked process map, or for the first one that is a SIPOC.
fn sipoc_of(all: &[Row], select: Option<&str>, named: &BTreeMap<String, String>, page: &mut Page) {
    let is_sipoc = |row: &&Row| field(Some(row), "kind") == "sipoc";
    let picked = select.or_else(|| all.iter().find(is_sipoc).map(|row| row.id.as_str()));
    let Some(row) = all
        .iter()
        .filter(is_sipoc)
        .find(|row| Some(row.id.as_str()) == picked)
    else {
        return;
    };
    let items = |name: &str| crate::diagram::items(&field(Some(row), name));
    let process = field(Some(row), "process");
    // The process is written by its name, without its identity.
    let process = named.get(&process).map_or_else(
        || field(Some(row), "name").to_owned(),
        |shown| {
            shown
                .split_once(' ')
                .map_or(shown.as_str(), |(_, name)| name)
                .to_owned()
        },
    );
    page.charts.push(crate::diagram::sipoc(
        &format!("SIPOC {}: {}", row.id, field(Some(row), "name")),
        &row.id,
        [
            items("suppliers"),
            items("inputs"),
            vec![process],
            items("outputs"),
            items("customers"),
        ],
    ));
}
