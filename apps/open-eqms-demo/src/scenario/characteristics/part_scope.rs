//! Which records belong to a part. A link is a record of the register Part scope (a part and a
//! record id); `link-part` makes them, for single records or for every record of a page. The
//! documents made for one part (the PPAP documents, the package for a supplier) then hold only
//! what belongs to it: the linked records, and the records that refer to them, and those that
//! refer to those, so that a failure mode of a linked design element, and the actions on it,
//! come with it. A part with no link gets the records of the whole project, as before.

use super::project_documents::{cell_text, PPAP_ELEMENT_DOCUMENTS, TEMPLATES};
use super::supplier_package::PackageTarget;
use super::*;
use std::collections::BTreeSet;

/// The record ids written in a text, such as "q-0041 The controlled document".
fn ids_in(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at + 2 < bytes.len() {
        if bytes[at] == b'q'
            && bytes[at + 1] == b'-'
            && bytes[at + 2].is_ascii_digit()
            && (at == 0 || !bytes[at - 1].is_ascii_alphanumeric())
        {
            let mut end = at + 2;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            found.push(text[at..end].to_owned());
            at = end;
        } else {
            at += 1;
        }
    }
    found
}

impl DemoApp {
    /// The part a text names: a PPAP part by its id or its part number, as (id, number).
    pub fn ppap_part(&mut self, named: &str) -> Result<(String, String), String> {
        let page = self.page("ppap", None)?;
        page.tables
            .iter()
            .find(|table| table.title == "Parts")
            .and_then(|parts| {
                parts.rows.iter().find_map(|row| {
                    let number = row.cells.get(1).map(cell_text).unwrap_or_default();
                    (row.id == named || number == named).then(|| (row.id.clone(), number))
                })
            })
            .ok_or_else(|| format!("{named} is not a PPAP part (add-ppap-part makes one)"))
    }

    /// The commands that link records to a part: the ones named, or every record of a page,
    /// without the links that already are.
    pub fn link_commands(
        &mut self,
        part: &str,
        records: &[String],
        page: Option<&str>,
    ) -> Result<Vec<Vec<String>>, String> {
        let (id, _) = self.ppap_part(part)?;
        let mut wanted = records.to_vec();
        if let Some(page) = page {
            let built = self.page(page, None)?;
            for table in &built.tables {
                wanted.extend(table.rows.iter().map(|row| row.id.clone()));
            }
        }
        let known = self.linked_records(&id)?;
        let mut seen = BTreeSet::new();
        Ok(wanted
            .into_iter()
            .filter(|record| !known.contains(record) && seen.insert(record.clone()))
            .map(|record| {
                vec![
                    "add-record".to_owned(),
                    "part-link".to_owned(),
                    format!("{id} {record}"),
                    format!("--part={id}"),
                    format!("--record={record}"),
                ]
            })
            .collect())
    }

    /// The records linked to a part, by its id or its number.
    fn linked_records(&mut self, part: &str) -> Result<BTreeSet<String>, String> {
        let (id, number) = self.ppap_part(part)?;
        let page = self.page("partscope", None)?;
        let mut linked = BTreeSet::new();
        if let Some(table) = page.tables.first() {
            let part_at = table.columns.iter().position(|c| c.starts_with("Part ("));
            let record_at = table.columns.iter().position(|c| c == "Record id");
            if let (Some(part_at), Some(record_at)) = (part_at, record_at) {
                for row in &table.rows {
                    let of = row.cells.get(part_at).map(cell_text).unwrap_or_default();
                    if of == id || of == number {
                        if let Some(record) = row.cells.get(record_at).map(cell_text) {
                            linked.insert(record);
                        }
                    }
                }
            }
        }
        Ok(linked)
    }

    /// The records that belong to the part of a submission: the linked ones and, to a depth of
    /// four steps, those that refer to them. `None` when nothing is linked to the part.
    pub fn part_scope(
        &mut self,
        target: &PackageTarget,
    ) -> Result<Option<BTreeSet<String>>, String> {
        self.scope_of_part(&target.part)
    }

    /// The same for a part by its id.
    pub(super) fn scope_of_part(&mut self, part: &str) -> Result<Option<BTreeSet<String>>, String> {
        let mut scope = self.linked_records(part)?;
        if scope.is_empty() {
            return Ok(None);
        }
        scope.insert(part.to_owned());
        let mut pages = BTreeSet::new();
        for template in TEMPLATES.iter().chain(PPAP_ELEMENT_DOCUMENTS.iter()) {
            pages.extend(template.pages());
        }
        // Every row of the source pages, with the records it refers to.
        let mut rows: Vec<(String, Vec<String>)> = Vec::new();
        for page in pages {
            for table in self.page(page, None)?.tables {
                for row in table.rows {
                    let refs = row
                        .cells
                        .iter()
                        .flat_map(|cell| ids_in(&cell_text(cell)))
                        .filter(|reference| *reference != row.id)
                        .collect();
                    rows.push((row.id, refs));
                }
            }
        }
        for _ in 0..4 {
            let before = scope.len();
            for (id, refs) in &rows {
                if !scope.contains(id) && refs.iter().any(|reference| scope.contains(reference)) {
                    scope.insert(id.clone());
                }
            }
            if scope.len() == before {
                break;
            }
        }
        Ok(Some(scope))
    }
}
