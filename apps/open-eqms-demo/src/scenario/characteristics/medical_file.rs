//! The file of a medical device: the documents ISO 13485, ISO 14971 and the usual files of the
//! regulations ask for (the description and intended use, the design plan, inputs and outputs,
//! the risk management file, verification, validation, transfer, changes, the device master
//! record, equipment and measuring devices, labelling and traceability, complaints and
//! post-market surveillance), made from the records of the project as official forms with the
//! block of document control, a text and a PDF for each. Nothing in them says the device
//! conforms: they show what is recorded, and what is not.

use super::form_control::form_of;
use super::project_documents::{csv_cell, path_of, MEDICAL_DOCUMENTS};
use super::*;
use crate::view_model::{Cell, TableRow, Tone};
use std::path::Path;

/// The folder the file of the device is made in when none is named.
pub const MEDICAL_FOLDER: &str = "Medical_Device_File";

const INDEX_FILE: &str = "Medical_Index.csv";

impl DemoApp {
    pub fn medical_folder(&self) -> String {
        format!("{}/{MEDICAL_FOLDER}", self.documents_folder())
    }

    /// Makes the documents of the file of a medical device in `folder`.
    pub fn make_medical_file(&mut self, folder: Option<&str>) -> Result<String, String> {
        let folder = folder.map_or_else(|| self.medical_folder(), str::to_owned);
        let root = Path::new(&folder);
        let mut index = vec![[
            "Id",
            "Form",
            "Document",
            "File",
            "Read from",
            "Records",
            "Revision",
            "Status",
        ]
        .map(str::to_owned)
        .to_vec()];
        let mut said = Vec::new();
        for template in &MEDICAL_DOCUMENTS {
            let made = self.write_document(root, template)?;
            index.push(vec![
                template.id.to_owned(),
                made.form.code.clone(),
                template.title.to_owned(),
                format!("{}.md", template.file),
                template.pages().join(" "),
                made.records.to_string(),
                made.revision.clone(),
                made.status.clone(),
            ]);
            said.push(format!(
                "  {} {}.md ({} records)",
                made.form.code, template.file, made.records
            ));
        }
        let mut text = String::from('\u{feff}');
        for line in &index {
            let cells = line.iter().map(|cell| csv_cell(cell)).collect::<Vec<_>>();
            text.push_str(&cells.join(","));
            text.push('\n');
        }
        std::fs::create_dir_all(root)
            .and_then(|()| std::fs::write(root.join(INDEX_FILE), text))
            .map_err(|error| format!("cannot write {folder}/{INDEX_FILE}: {error}"))?;
        self.write_made_for(root)?;
        Ok(format!(
            "made the {} documents of the medical device file ({} files, a PDF beside each, and {INDEX_FILE}) in {folder}\n{}",
            MEDICAL_DOCUMENTS.len(),
            MEDICAL_DOCUMENTS.len() * 2 + 1,
            said.join("\n")
        ))
    }

    /// The rows of the table of the medical documents on the page of the project documents:
    /// each with its form, records and whether the file is the same as the records now.
    pub(super) fn medical_rows(&mut self) -> Result<Vec<TableRow>, String> {
        let folder = self.medical_folder();
        let mut rows = Vec::new();
        for template in &MEDICAL_DOCUMENTS {
            let made = self.document_made_like_on_disk(template, &folder)?;
            let on_disk = std::fs::read(path_of(Path::new(&folder), template, "md"));
            let pdf_same = std::fs::read(path_of(Path::new(&folder), template, "pdf"))
                .is_ok_and(|bytes| bytes == made.pdf);
            let (status, tone) = match on_disk {
                Err(_) => ("not made", Tone::Blue),
                Ok(bytes) if bytes == made.text.as_bytes() && pdf_same => {
                    ("up to date", Tone::Green)
                }
                Ok(_) => ("out of date", Tone::Orange),
            };
            rows.push(TableRow {
                id: template.id.to_owned(),
                cells: vec![
                    Cell::Link(template.id.to_owned()),
                    Cell::text(template.title),
                    Cell::text(format!("{}.md", template.file)),
                    Cell::text(made.records.to_string()),
                    Cell::text(format!("{} rev {}", form_of(template).code, made.revision)),
                    Cell::Pill(status.to_owned(), tone),
                ],
            });
        }
        Ok(rows)
    }
}
