//! Charts and diagrams made from a template and the table of a page (`chart_templates`). A saved
//! chart is a record of the register `chart`: which template, which page, which columns. The
//! picture is drawn from the page every time, so it always says what the records say.
//!
//! A selection is a saved chart (`q-0040`), a page (`claims`), a page and a template
//! (`claims_pareto`), or a template (`pareto`). A box of a diagram adds its record
//! (`claims_tree_q-0012`).

use super::super::workspace::{field as form_field, fixed, form, text_arg};
use super::super::*;
use super::field;
use super::operations::{action, table};
use crate::chart_templates::{draw, pickable, template_of, Drawn, Picks, SOURCES, TEMPLATES};
use crate::view_model::{
    navigation, ActionForm, Cell, DetailPanel, FieldArg, FieldKind, Finding, FormArg, Page, Table,
    TableRow,
};

const REGISTER: &str = "chart";
const TYPE: &str = "registry.chart";

/// What is to be drawn.
struct Asked {
    /// The selection without the record of a box.
    key: String,
    title: String,
    source: String,
    template: Option<&'static crate::chart_templates::Template>,
    picks: Picks,
    /// Which table of the page, from 1; none is the first one with records.
    table: Option<usize>,
    record: Option<String>,
}

/// The title the menu gives a page.
fn page_title(id: &str) -> String {
    navigation()
        .into_iter()
        .flat_map(|section| section.items)
        .find(|item| item.id == id)
        .map_or_else(|| id.to_owned(), |item| item.title.to_owned())
}

/// The table of a page to draw.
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
            .ok_or_else(|| format!("{} has no records to draw yet", page.title)),
    }
}

/// The templates, as a table. With a page before the name a click draws that page.
fn gallery(title: &str, page: Option<(&str, &Table)>) -> Table {
    table(
        title,
        &[
            "ID",
            "Template",
            "Kind",
            "What it is for",
            "Columns it takes",
        ],
        TEMPLATES
            .iter()
            .filter(|template| {
                page.is_none_or(|(id, data)| {
                    draw(template, "", id, data, &Picks::default()).is_ok()
                })
            })
            .map(|template| {
                let id = match page {
                    Some((id, _)) => format!("{id}_{}", template.id),
                    None => template.id.to_owned(),
                };
                TableRow {
                    cells: vec![
                        Cell::Link(id.clone()),
                        Cell::text(template.title),
                        Cell::text(template.kind),
                        Cell::text(template.use_for),
                        Cell::text(template.needs),
                    ],
                    id,
                }
            })
            .collect(),
    )
}

/// Offers the charts of a page on the page itself, when it has something to draw.
pub(super) fn offer(id: &str, page: &mut Page) {
    if SOURCES.contains(&id) && page.tables.iter().any(|table| table.rows.len() > 1) {
        page.actions
            .push(action("Charts", &format!("page charts --select={id}")));
    }
}

impl DemoApp {
    fn asked_chart(&self, select: &str) -> Result<Option<Asked>, String> {
        let mut parts = select.splitn(3, '_');
        let first = parts.next().unwrap_or_default();
        let box_of = |text: Option<&str>| text.filter(|id| *id != "-").map(str::to_owned);
        if SOURCES.contains(&first) {
            let template = match parts.next() {
                None => None,
                Some(id) => {
                    Some(template_of(id).ok_or_else(|| format!("there is no template {id}"))?)
                }
            };
            return Ok(Some(Asked {
                key: match template {
                    Some(template) => format!("{first}_{}", template.id),
                    None => first.to_owned(),
                },
                title: page_title(first),
                source: first.to_owned(),
                template,
                picks: Picks::default(),
                table: None,
                record: box_of(parts.next()),
            }));
        }
        if template_of(first).is_some() {
            return Ok(None);
        }
        let row = self
            .fetch_quality(TYPE, first)
            .map_err(|_| format!("{first} is not a chart, a page with data or a template"))?;
        let said = |name: &str| field(Some(&row), name);
        let record = select
            .strip_prefix(first)
            .and_then(|rest| rest.strip_prefix('_'));
        Ok(Some(Asked {
            key: first.to_owned(),
            title: said("name"),
            source: said("source"),
            template: template_of(&said("template")),
            picks: Picks {
                by: said("by"),
                value: said("value"),
                second: said("second"),
            },
            table: row.number("table").map(|number| number as usize),
            record: box_of(record),
        }))
    }

    pub(super) fn page_charts(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        // The list of saved charts; a chart of it is drawn when none is asked for.
        let saved = select
            .map(|text| text.split('_').next().unwrap_or(text))
            .filter(|id| self.fetch_quality(TYPE, id).is_ok());
        let mut page = self.page_register("charts", saved)?;
        page.charts.clear();
        let nothing_saved = page.tables[0].rows.is_empty();
        if nothing_saved {
            page.findings.clear();
        }
        page.tables[0].title = "Saved charts".to_owned();
        let first = page.first_row();
        let asked = match select.or(first.as_deref()) {
            Some(text) => self.asked_chart(text)?,
            None => None,
        };
        let Some(asked) = asked else {
            if let Some(template) = select.and_then(template_of) {
                page.detail = Some(DetailPanel {
                    title: template.title.to_owned(),
                    fields: vec![
                        ("Kind".to_owned(), Cell::text(template.kind)),
                        ("What it is for".to_owned(), Cell::text(template.use_for)),
                        ("Columns it takes".to_owned(), Cell::text(template.needs)),
                    ],
                });
            }
            if nothing_saved {
                page.findings.push(Finding {
                    title:
                        "nothing is saved yet: press Charts on any page with records, or New chart"
                            .to_owned(),
                    items: Vec::new(),
                });
            }
            page.tables.push(gallery("Templates", None));
            return Ok(page);
        };

        // The picture has the room: how many charts are saved belongs to the list of them.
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
                page.tables.push(gallery("Templates", None));
                return Ok(page);
            }
        };
        page.tables.push(gallery(
            &format!("What can be drawn from {}", source.title),
            Some((&asked.source, data)),
        ));
        // A page on its own is drawn with the first template that suits it.
        let found: Result<(&str, Drawn), String> = match asked.template {
            Some(template) => draw(template, &asked.title, &asked.key, data, &asked.picks)
                .map(|drawn| (template.title, drawn)),
            None => TEMPLATES
                .iter()
                .find_map(|template| {
                    let key = format!("{}_{}", asked.key, template.id);
                    draw(template, &asked.title, &key, data, &asked.picks)
                        .ok()
                        .map(|drawn| (template.title, drawn))
                })
                .ok_or_else(|| "no template suits the table of this page".to_owned()),
        };
        match found {
            Ok((template, drawn)) => {
                if Some(asked.key.as_str()) != saved.or(first.as_deref()) {
                    page.detail = Some(DetailPanel {
                        title: format!("{template} of {}", asked.title),
                        fields: drawn
                            .used
                            .iter()
                            .map(|(what, column)| (what.clone(), Cell::text(column.clone())))
                            .collect(),
                    });
                }
                page.charts.push(drawn.chart);
                let columns = drawn.columns.iter().map(String::as_str).collect::<Vec<_>>();
                let figures = drawn
                    .rows
                    .into_iter()
                    .map(|cells| TableRow {
                        id: asked.key.clone(),
                        cells: cells.into_iter().map(Cell::text).collect(),
                    })
                    .collect();
                page.tables
                    .push(table("Figures of the chart", &columns, figures));
                if !drawn.notes.is_empty() {
                    page.findings.push(Finding {
                        title: "not everything is in the picture".to_owned(),
                        items: drawn.notes,
                    });
                }
            }
            Err(why) => page.findings.push(Finding {
                title: format!("cannot be drawn: {why}"),
                items: Vec::new(),
            }),
        }
        if let Some(record) = &asked.record {
            if let Ok(of) = self.page(&asked.source, Some(record)) {
                page.detail = of.detail.or(page.detail);
                page.actions.push(action(
                    "Open the record",
                    &format!("page {} --select={record}", asked.source),
                ));
            }
        }
        Ok(page)
    }

    /// The form that saves a chart. From the picture of a page it offers the columns of that
    /// page; without one it asks for the page, and the template chooses the columns.
    pub(crate) fn chart_form(&mut self, select: Option<&str>) -> Result<ActionForm, String> {
        let templates = TEMPLATES
            .iter()
            .map(|template| (template.id.to_owned(), template.title.to_owned()))
            .collect();
        let asked = match select {
            Some(text) => self.asked_chart(text).ok().flatten(),
            None => None,
        };
        let chosen = asked
            .as_ref()
            .and_then(|asked| asked.template)
            .or_else(|| select.and_then(template_of))
            .unwrap_or(&TEMPLATES[0]);
        let mut args = vec![
            fixed(REGISTER),
            text_arg("Name"),
            form_field(
                "Template",
                FieldArg::Option("template"),
                FieldKind::Choice(templates),
                chosen.id,
                true,
            ),
        ];
        let Some(asked) = asked else {
            args.push(form_field(
                "Page the data is from",
                FieldArg::Option("source"),
                FieldKind::Choice(
                    SOURCES
                        .iter()
                        .map(|id| ((*id).to_owned(), page_title(id)))
                        .collect(),
                ),
                SOURCES[0],
                true,
            ));
            return Ok(form("New chart", "add-record", args));
        };
        args.push(FormArg::Fixed(format!("--source={}", asked.source)));
        if let Some(number) = asked.table {
            args.push(FormArg::Fixed(format!("--table={number}")));
        }
        let source = self.page(&asked.source, None)?;
        let (all, numbers) = pickable(table_of(&source, asked.table)?);
        let choice = |columns: &[String]| {
            FieldKind::Choice(
                std::iter::once((String::new(), "(chosen by the template)".to_owned()))
                    .chain(columns.iter().map(|name| (name.clone(), name.clone())))
                    .collect(),
            )
        };
        for (label, name, columns, preset) in [
            ("Group", "by", &all, &asked.picks.by),
            ("Value", "value", &numbers, &asked.picks.value),
            ("Second", "second", &all, &asked.picks.second),
        ] {
            args.push(form_field(
                label,
                FieldArg::Option(name),
                choice(columns),
                preset,
                false,
            ));
        }
        Ok(form(
            &format!("New chart of {}", page_title(&asked.source)),
            "add-record",
            args,
        ))
    }
}
