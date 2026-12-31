//! The package for a supplier who makes a part and submits it by PPAP: the documents the
//! supplier needs to make the part (requirements, drawings, bill of materials, process plan,
//! control plan, test plans), a cover note, the list of what was handed over and the list of the
//! 18 PPAP elements the level asks back. The package is a folder of files made from the records
//! of the project and of the submission; nothing is stored in the container.

use super::project_documents::{cell_text, csv_cell, TEMPLATES};
use super::*;
use std::path::Path;

/// The documents that go to a supplier, by the id of the template.
pub const HANDED_OVER: [&str; 6] = [
    "requirements",
    "drawings",
    "bom",
    "process",
    "controlplan",
    "testplans",
];

/// The submission to a customer a package is made for, with its part.
#[derive(Clone, Debug)]
pub struct PackageTarget {
    pub submission: String,
    pub part: String,
    pub part_number: String,
    pub part_name: String,
    pub customer: String,
    pub supplier: String,
    pub level: String,
    pub revision: String,
    pub reason: String,
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn register(lines: &[Vec<String>]) -> String {
    let mut text = String::from('\u{feff}');
    for line in lines {
        let cells = line.iter().map(|cell| csv_cell(cell)).collect::<Vec<_>>();
        text.push_str(&cells.join(","));
        text.push('\n');
    }
    text
}

impl DemoApp {
    /// Every submission of a part, as a package may be made for it.
    pub fn package_targets(&mut self) -> Result<Vec<PackageTarget>, String> {
        let page = self.page("ppap", None)?;
        let find = |title: &str| page.tables.iter().find(|table| table.title == title);
        let (Some(submissions), Some(parts)) = (find("Submissions"), find("Parts")) else {
            return Ok(Vec::new());
        };
        let mut found = Vec::new();
        for row in &submissions.rows {
            let text = |at: usize| row.cells.get(at).map(cell_text).unwrap_or_default();
            let part = text(1);
            let Some(part_row) = parts.rows.iter().find(|candidate| candidate.id == part) else {
                continue;
            };
            let of_part = |at: usize| part_row.cells.get(at).map(cell_text).unwrap_or_default();
            found.push(PackageTarget {
                submission: row.id.clone(),
                part,
                part_number: of_part(1),
                part_name: of_part(2),
                customer: of_part(3),
                supplier: of_part(4),
                level: text(2).trim_start_matches("Level ").to_owned(),
                revision: text(3),
                reason: text(4),
            });
        }
        Ok(found)
    }

    /// The submission a package is made for: a submission, or a part (its latest submission).
    pub fn package_target(&mut self, id: &str) -> Result<PackageTarget, String> {
        let targets = self.package_targets()?;
        targets
            .iter()
            .find(|target| target.submission == id)
            .or_else(|| {
                targets
                    .iter()
                    .rev()
                    .find(|target| target.part == id || target.part_number == id)
            })
            .cloned()
            .ok_or_else(|| {
                format!(
                    "{id} is not a PPAP submission or a part with one: add-ppap-part and add-ppap-submission make them"
                )
            })
    }

    /// The folder a package is made in when none is named: beside the project documents.
    pub fn package_folder(&self, target: &PackageTarget) -> String {
        format!(
            "{}/Supplier_Package_{}",
            self.documents_folder(),
            target.submission
        )
    }

    /// Makes the package for a submission in `folder`.
    pub fn make_supplier_package(
        &mut self,
        id: &str,
        folder: Option<&str>,
    ) -> Result<String, String> {
        let target = self.package_target(id)?;
        let scope = self.part_scope(&target)?;
        let said = super::ppap_package::scope_said(&scope);
        self.document_scope = scope;
        let made = self.make_supplier_package_for(target, folder);
        self.document_scope = None;
        made.map(|text| format!("{said}\n{text}"))
    }

    fn make_supplier_package_for(
        &mut self,
        target: PackageTarget,
        folder: Option<&str>,
    ) -> Result<String, String> {
        let folder = folder.map_or_else(|| self.package_folder(&target), str::to_owned);
        let folder_path = Path::new(&folder);
        std::fs::create_dir_all(folder_path)
            .map_err(|error| format!("cannot make the folder {folder}: {error}"))?;
        self.write_made_for(folder_path)?;

        let mut handed = vec![vec![
            "Document".to_owned(),
            "File".to_owned(),
            "What it is".to_owned(),
        ]];
        let mut said = Vec::new();
        for id in HANDED_OVER {
            let Some(template) = TEMPLATES.iter().find(|template| template.id == id) else {
                continue;
            };
            let made = self.write_document(folder_path, template)?;
            let file = format!(
                "{}/{}.{}",
                template.phase,
                template.file,
                template.extension()
            );
            said.push(format!("  {file} ({} records)", made.records));
            handed.push(vec![
                template.title.to_owned(),
                file,
                template.purpose.to_owned(),
            ]);
        }

        // What the level asks back: the 18 elements of the submission.
        let page = self.page("ppap", Some(&target.submission))?;
        let mut back = vec![vec![
            "No".to_owned(),
            "Element".to_owned(),
            "The level asks".to_owned(),
            "Now".to_owned(),
            "In submission".to_owned(),
            "Document".to_owned(),
        ]];
        let mut to_submit = 0;
        if let Some(table) = page
            .tables
            .iter()
            .find(|table| table.title.starts_with("The 18 elements of"))
        {
            for row in &table.rows {
                let cells = row.cells.iter().skip(1).map(cell_text).collect::<Vec<_>>();
                if cells.get(2).map(String::as_str) == Some("Submit to customer") {
                    to_submit += 1;
                }
                back.push(cells);
            }
        }

        let supplier = if target.supplier.is_empty() {
            "(no supplier named on the part)".to_owned()
        } else {
            target.supplier.clone()
        };
        let mut note = format!("# Package for the supplier {supplier}\n\n");
        note.push_str(&format!(
            "- Part: {} {} ({})\n- Customer: {}\n- Submission: {}, level {}, revision {}, reason: {}\n\n",
            target.part_number,
            target.part_name,
            target.part,
            target.customer,
            target.submission,
            target.level,
            target.revision,
            target.reason
        ));
        note.push_str("## What is handed over\n\n");
        note.push_str("The documents the part is made and checked by, as the records of the project say now (a PDF is beside each). `Handover_List.csv` lists them.\n\n");
        for line in handed.iter().skip(1) {
            note.push_str(&format!("- {}: {}\n", line[0], line[1]));
        }
        note.push_str(&format!(
            "\n## What is asked back\n\nA PPAP submission at level {}. The 18 elements are in `Return_List.csv`; {to_submit} of them are to be submitted to the customer at this level, the others are kept by the supplier or defined by the customer.\n",
            target.level
        ));
        write(&folder_path.join("Cover_Note.md"), &note)?;
        write(&folder_path.join("Handover_List.csv"), &register(&handed))?;
        write(&folder_path.join("Return_List.csv"), &register(&back))?;
        Ok(format!(
            "made the supplier package of {} ({}) in {folder}: {} documents with their PDFs, Cover_Note.md, Handover_List.csv, Return_List.csv\n{}",
            target.submission,
            supplier,
            HANDED_OVER.len(),
            said.join("\n")
        ))
    }
}
