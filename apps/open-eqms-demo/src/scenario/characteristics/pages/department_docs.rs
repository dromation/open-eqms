//! The documents between departments: who makes what for whom, and what the application
//! already makes.

use super::super::*;
use super::operations::{action, kpi, table};
use super::{field, rows};
use crate::docs_model::DEPARTMENT_DOCUMENT_TYPE;
use crate::view_model::{Cell, Finding, Page, TableRow, Tone};

fn departments(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

impl DemoApp {
    pub(super) fn page_department_documents(
        &mut self,
        select: Option<&str>,
    ) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut docs = rows(&self.query_quality(DEPARTMENT_DOCUMENT_TYPE, None, None)?);
        docs.sort_by_key(|doc| (field(Some(doc), "from"), field(Some(doc), "title")));
        if let Some(id) = select {
            if !docs.iter().any(|doc| doc.id == id) {
                return Err(format!("{id} is not a document of the register"));
            }
        }
        let made = docs.iter().filter(|doc| doc.text("app").is_some()).count();
        let mut produces = BTreeMap::<String, usize>::new();
        let mut needs = BTreeMap::<String, usize>::new();
        for doc in &docs {
            *produces.entry(field(Some(doc), "from")).or_default() += 1;
            for department in departments(&field(Some(doc), "to")) {
                *needs.entry(department).or_default() += 1;
            }
        }
        let names = produces
            .keys()
            .chain(needs.keys())
            .cloned()
            .collect::<BTreeSet<_>>();
        let mut page = Page {
            id: "departmentdocs".to_owned(),
            title: "Documents between departments".to_owned(),
            description: "The documents each department makes for the others, how often, and which the application already makes."
                .to_owned(),
            actions: vec![
                action("New document", "add-department-document"),
                action("Load usual documents", "load-department-documents"),
            ],
            kpis: vec![
                kpi("Documents", docs.len(), "in the register", Tone::Blue),
                kpi("Made by the application", made, "a page or a command makes them", Tone::Green),
                kpi(
                    "Not yet made by it",
                    docs.len() - made,
                    "still on paper or in a workbook",
                    if docs.len() > made { Tone::Orange } else { Tone::Green },
                ),
                kpi("Departments", names.len(), "make or need documents", Tone::Blue),
            ],
            charts: Vec::new(),
            tables: vec![table(
                "Documents",
                &["ID", "Document", "Made by", "Needed by", "How often", "In the application"],
                docs.iter()
                    .map(|doc| TableRow {
                        id: doc.id.clone(),
                        cells: vec![
                            Cell::Link(doc.id.clone()),
                            Cell::text(field(Some(doc), "title")),
                            Cell::text(field(Some(doc), "from")),
                            Cell::text(field(Some(doc), "to")),
                            Cell::text(field(Some(doc), "when")),
                            match doc.text("app") {
                                Some(app) => Cell::Pill(app, Tone::Green),
                                None => Cell::Pill("not yet".to_owned(), Tone::Orange),
                            },
                        ],
                    })
                    .collect(),
            )],
            detail: None,
            findings: Vec::new(),
        };
        if !names.is_empty() {
            page.tables.push(table(
                "By department",
                &["Department", "Makes", "Needs"],
                names
                    .iter()
                    .map(|name| TableRow {
                        id: name.clone(),
                        cells: vec![
                            Cell::text(name.clone()),
                            Cell::text(produces.get(name).copied().unwrap_or(0).to_string()),
                            Cell::text(needs.get(name).copied().unwrap_or(0).to_string()),
                        ],
                    })
                    .collect(),
            ));
        }
        if docs.is_empty() {
            page.findings.push(Finding {
                title: "no document yet: use Load usual documents for a start, or New document"
                    .to_owned(),
                items: Vec::new(),
            });
        }
        Ok(page)
    }
}
