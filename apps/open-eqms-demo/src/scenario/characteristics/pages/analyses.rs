//! Analyses: methods for engineering, research and market work on the table of any page
//! (`method_templates`): the numbers described, two columns tried against each other, groups
//! compared, the main effects of a two-level experiment, a weighted decision matrix, a Pareto,
//! shares and their concentration. A saved run is a record of the register `method-run`: which
//! method, which page, which columns, weights and filter. It is worked out anew from the records
//! every time and names the records it was worked out from.
//!
//! A selection is a saved run (`q-0040`), a page (`claims`), or a page and a method
//! (`claims_pareto`).

use super::super::*;
use super::field;
use super::operations::{action, table};
use crate::chart_templates::SOURCES;
use crate::method_templates::{apply, method_of, records_table, Choice, Method, METHODS};
use crate::view_model::{navigation, Cell, DetailPanel, Finding, Page, Table, TableRow};

const TYPE: &str = "registry.method_run";

struct Asked {
    title: String,
    source: String,
    method: Option<&'static Method>,
    choice: Choice,
    table: Option<usize>,
}

fn page_title(id: &str) -> String {
    navigation()
        .into_iter()
        .flat_map(|section| section.items)
        .find(|item| item.id == id)
        .map_or_else(|| id.to_owned(), |item| item.title.to_owned())
}

fn table_of(page: &Page, asked: Option<usize>) -> Result<&Table, String> {
    match asked {
        Some(number) => page.tables.get(number.wrapping_sub(1)).ok_or_else(|| {
            format!(
                "{} has no table {number}; it has {}",
                page.title,
                page.tables.len()
            )
        }),
        None => page
            .tables
            .iter()
            .find(|table| !table.rows.is_empty())
            .ok_or_else(|| format!("{} has no records to work on yet", page.title)),
    }
}

/// The methods, as a table. With a page before the name a click works that page out.
fn gallery(title: &str, page: Option<(&str, &Table)>) -> Table {
    table(
        title,
        &["ID", "Method", "Field", "What it is for", "Needs"],
        METHODS
            .iter()
            .filter(|method| {
                page.is_none_or(|(_, data)| apply(method, "", data, &Choice::default()).is_ok())
            })
            .map(|method| {
                let id = match page {
                    Some((id, _)) => format!("{id}_{}", method.id),
                    None => method.id.to_owned(),
                };
                TableRow {
                    cells: vec![
                        Cell::Link(id.clone()),
                        Cell::text(method.title),
                        Cell::text(method.group),
                        Cell::text(method.use_for),
                        Cell::text(method.needs),
                    ],
                    id,
                }
            })
            .collect(),
    )
}

/// Offers the methods on a page on the page itself, when it has records to work on.
pub(super) fn offer(id: &str, page: &mut Page) {
    if SOURCES.contains(&id) && page.tables.iter().any(|table| table.rows.len() >= 3) {
        page.actions
            .push(action("Analyses", &format!("page analyses --select={id}")));
    }
}

impl DemoApp {
    fn asked_run(&self, select: &str) -> Result<Option<Asked>, String> {
        let mut parts = select.splitn(2, '_');
        let first = parts.next().unwrap_or_default();
        if SOURCES.contains(&first) {
            let method = match parts.next() {
                None => None,
                Some(id) => Some(method_of(id).ok_or_else(|| format!("there is no method {id}"))?),
            };
            return Ok(Some(Asked {
                title: page_title(first),
                source: first.to_owned(),
                method,
                choice: Choice::default(),
                table: None,
            }));
        }
        if method_of(first).is_some() {
            return Ok(None);
        }
        let row = self
            .fetch_quality(TYPE, first)
            .map_err(|_| format!("{first} is not a saved run, a page with data or a method"))?;
        let said = |name: &str| field(Some(&row), name);
        Ok(Some(Asked {
            title: said("name"),
            source: said("source"),
            method: method_of(&said("method")),
            choice: Choice {
                value: said("value"),
                group: said("group"),
                second: said("second"),
                weights: said("weights"),
                filter_column: said("filter_column"),
                filter_value: said("filter_value"),
            },
            table: row.number("table").map(|number| number as usize),
        }))
    }

    pub(super) fn page_analyses(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let saved = select
            .map(|text| text.split('_').next().unwrap_or(text))
            .filter(|id| self.fetch_quality(TYPE, id).is_ok());
        let mut page = self.page_register("analyses", saved)?;
        page.charts.clear();
        let nothing_saved = page.tables[0].rows.is_empty();
        if nothing_saved {
            page.findings.clear();
        }
        page.tables[0].title = "Saved runs".to_owned();
        let first = page.first_row();
        let asked = match select.or(first.as_deref()) {
            Some(text) => self.asked_run(text)?,
            None => None,
        };
        let Some(asked) = asked else {
            if let Some(method) = select.and_then(method_of) {
                page.detail = Some(DetailPanel {
                    title: method.title.to_owned(),
                    fields: vec![
                        ("Field".to_owned(), Cell::text(method.group)),
                        ("What it is for".to_owned(), Cell::text(method.use_for)),
                        ("Needs".to_owned(), Cell::text(method.needs)),
                    ],
                });
            }
            if nothing_saved {
                page.findings.push(Finding {
                    title:
                        "nothing is saved yet: press Analyses on any page with records, or New run"
                            .to_owned(),
                    items: Vec::new(),
                });
            }
            page.tables.push(gallery("Methods", None));
            return Ok(page);
        };

        page.kpis.clear();
        if saved.is_none() && select.is_some() {
            page.tables.clear();
            page.detail = None;
        }
        page.actions
            .push(action("Open the page", &format!("page {}", asked.source)));
        let source = self.page(&asked.source, None)?;
        let data = match table_of(&source, asked.table) {
            Ok(data) => data,
            Err(why) => {
                page.findings.push(Finding {
                    title: why,
                    items: Vec::new(),
                });
                page.tables.push(gallery("Methods", None));
                return Ok(page);
            }
        };
        page.tables.push(gallery(
            &format!("What can be worked out of {}", source.title),
            Some((&asked.source, data)),
        ));
        // A page on its own is worked on with the first method that suits it.
        let found = match asked.method {
            Some(method) => {
                apply(method, &asked.title, data, &asked.choice).map(|done| (method, done))
            }
            None => METHODS
                .iter()
                .find_map(|method| {
                    apply(method, &asked.title, data, &asked.choice)
                        .ok()
                        .map(|done| (method, done))
                })
                .ok_or_else(|| "no method suits the table of this page".to_owned()),
        };
        match found {
            Ok((method, done)) => {
                let mut fields = vec![
                    ("Method".to_owned(), Cell::text(method.title)),
                    ("Page".to_owned(), Cell::text(source.title.clone())),
                ];
                fields.extend(
                    done.used
                        .iter()
                        .map(|(what, value)| (what.clone(), Cell::text(value.clone()))),
                );
                page.detail = Some(DetailPanel {
                    title: format!("{} of {}", method.title, asked.title),
                    fields,
                });
                // What is worked out is the page: the figures first, the tables after, and
                // last the records it is worked out from.
                page.kpis = done.kpis.clone();
                let mut shown = done.tables.clone();
                shown.extend(records_table(&done));
                page.tables.splice(0..0, shown);
                if !done.notes.is_empty() {
                    page.findings.push(Finding {
                        title: "how to read it".to_owned(),
                        items: done.notes,
                    });
                }
            }
            Err(why) => page.findings.push(Finding {
                title: format!("cannot be worked out: {why}"),
                items: Vec::new(),
            }),
        }
        Ok(page)
    }
}
