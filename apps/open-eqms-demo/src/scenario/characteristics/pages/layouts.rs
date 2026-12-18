//! Layouts and saved views: the table of any page shown in another form than the plain table
//! (`layout_templates`): a summary, cards, a sheet to sign, a board, a cross table, a checklist,
//! a compact list. A saved view is a record of the register `view`: which layout, which page,
//! which columns and which filter. It is laid out anew from the records every time, and a PDF of
//! the page is a PDF of the layout.
//!
//! A selection is a saved view (`q-0040`), a page (`claims`), or a page and a layout
//! (`claims_board`).

use super::super::*;
use super::field;
use super::operations::{action, table};
use crate::chart_templates::SOURCES;
use crate::layout_templates::{lay_out, layout_of, Choice, Layout, LAYOUTS};
use crate::view_model::{navigation, Cell, DetailPanel, Finding, Page, Table, TableRow};

const TYPE: &str = "registry.view";

struct Asked {
    title: String,
    source: String,
    layout: Option<&'static Layout>,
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
            .ok_or_else(|| format!("{} has no records to lay out yet", page.title)),
    }
}

/// The layouts, as a table. With a page before the name a click lays that page out.
fn gallery(title: &str, page: Option<(&str, &Table)>) -> Table {
    table(
        title,
        &["ID", "Layout", "Kind", "What it is for", "Needs"],
        LAYOUTS
            .iter()
            .filter(|layout| {
                page.is_none_or(|(_, data)| lay_out(layout, "", data, &Choice::default()).is_ok())
            })
            .map(|layout| {
                let id = match page {
                    Some((id, _)) => format!("{id}_{}", layout.id),
                    None => layout.id.to_owned(),
                };
                TableRow {
                    cells: vec![
                        Cell::Link(id.clone()),
                        Cell::text(layout.title),
                        Cell::text(layout.kind),
                        Cell::text(layout.use_for),
                        Cell::text(layout.needs),
                    ],
                    id,
                }
            })
            .collect(),
    )
}

/// Offers the layouts of a page on the page itself, when it has records to lay out.
pub(super) fn offer(id: &str, page: &mut Page) {
    if SOURCES.contains(&id) && page.tables.iter().any(|table| !table.rows.is_empty()) {
        page.actions
            .push(action("Layouts", &format!("page layouts --select={id}")));
    }
}

impl DemoApp {
    fn asked_view(&self, select: &str) -> Result<Option<Asked>, String> {
        let mut parts = select.splitn(2, '_');
        let first = parts.next().unwrap_or_default();
        if SOURCES.contains(&first) {
            let layout = match parts.next() {
                None => None,
                Some(id) => Some(layout_of(id).ok_or_else(|| format!("there is no layout {id}"))?),
            };
            return Ok(Some(Asked {
                title: page_title(first),
                source: first.to_owned(),
                layout,
                choice: Choice::default(),
                table: None,
            }));
        }
        if layout_of(first).is_some() {
            return Ok(None);
        }
        let row = self
            .fetch_quality(TYPE, first)
            .map_err(|_| format!("{first} is not a view, a page with data or a layout"))?;
        let said = |name: &str| field(Some(&row), name);
        Ok(Some(Asked {
            title: said("name"),
            source: said("source"),
            layout: layout_of(&said("template")),
            choice: Choice {
                group: said("group"),
                second: said("second"),
                filter_column: said("filter_column"),
                filter_value: said("filter_value"),
            },
            table: row.number("table").map(|number| number as usize),
        }))
    }

    pub(super) fn page_layouts(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let saved = select
            .map(|text| text.split('_').next().unwrap_or(text))
            .filter(|id| self.fetch_quality(TYPE, id).is_ok());
        let mut page = self.page_register("layouts", saved)?;
        page.charts.clear();
        let nothing_saved = page.tables[0].rows.is_empty();
        if nothing_saved {
            page.findings.clear();
        }
        page.tables[0].title = "Saved views".to_owned();
        let first = page.first_row();
        let asked = match select.or(first.as_deref()) {
            Some(text) => self.asked_view(text)?,
            None => None,
        };
        let Some(asked) = asked else {
            if let Some(layout) = select.and_then(layout_of) {
                page.detail = Some(DetailPanel {
                    title: layout.title.to_owned(),
                    fields: vec![
                        ("Kind".to_owned(), Cell::text(layout.kind)),
                        ("What it is for".to_owned(), Cell::text(layout.use_for)),
                        ("Needs".to_owned(), Cell::text(layout.needs)),
                    ],
                });
            }
            if nothing_saved {
                page.findings.push(Finding {
                    title:
                        "nothing is saved yet: press Layouts on any page with records, or New view"
                            .to_owned(),
                    items: Vec::new(),
                });
            }
            page.tables.push(gallery("Layouts", None));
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
                page.tables.push(gallery("Layouts", None));
                return Ok(page);
            }
        };
        page.tables.push(gallery(
            &format!("What can be shown of {}", source.title),
            Some((&asked.source, data)),
        ));
        // A page on its own is shown with the first layout that suits it.
        let found = match asked.layout {
            Some(layout) => {
                lay_out(layout, &asked.title, data, &asked.choice).map(|laid| (layout, laid))
            }
            None => LAYOUTS
                .iter()
                .find_map(|layout| {
                    lay_out(layout, &asked.title, data, &asked.choice)
                        .ok()
                        .map(|laid| (layout, laid))
                })
                .ok_or_else(|| "no layout suits the table of this page".to_owned()),
        };
        match found {
            Ok((layout, laid)) => {
                page.detail = Some(DetailPanel {
                    title: format!("{} of {}", layout.title, asked.title),
                    fields: laid
                        .used
                        .iter()
                        .map(|(what, value)| (what.clone(), Cell::text(value.clone())))
                        .collect(),
                });
                // What is laid out is the page: the figures first, the tables after.
                page.kpis = laid.kpis;
                page.tables.splice(0..0, laid.tables);
                if !laid.notes.is_empty() {
                    page.findings.push(Finding {
                        title: "not everything is shown".to_owned(),
                        items: laid.notes,
                    });
                }
            }
            Err(why) => page.findings.push(Finding {
                title: format!("cannot be shown: {why}"),
                items: Vec::new(),
            }),
        }
        Ok(page)
    }
}
