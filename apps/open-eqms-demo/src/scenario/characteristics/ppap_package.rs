//! The documents of a PPAP submission, made for its level. The submission has the 18 elements
//! and the level says what each asks: submit to the customer, retain at the supplier, or what
//! the customer defines. For each element the document is, in this order: the file that was
//! given for it (a document of ours made outside, or a foreign one, say of a supplier), copied
//! into the folder; a document made from the records of the project, as a text with its PDF;
//! the Part Submission Warrant made from the submission itself; or a line in the index that says
//! what has to be brought. One PDF holds everything that is made and is to be submitted.

use super::form_control::warrant_form;
use super::project_documents::{cell_text, csv_cell, draw_tables, PPAP_ELEMENT_DOCUMENTS};
use super::supplier_package::PackageTarget;
use super::*;
use crate::pdf::Document;
use crate::ppap_model::ELEMENTS;
use std::path::Path;

/// What cannot be made from records, by the key of the element.
fn to_bring(key: &str) -> &'static str {
    match key {
        "customer_engineering_approval" => {
            "given by the customer: set the file of the element to the approval"
        }
        "aar" => "the appearance approval report: set the file of the element",
        "sample_production_parts" | "master_sample" => "a physical item, no document",
        _ => "no records feed this element: set the file of the element",
    }
}

/// The name of an element as a name of a file: letters and digits, one underscore between.
fn file_stem(name: &str) -> String {
    name.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

/// What the documents of a part were made from.
pub(super) fn scope_said(scope: &Option<std::collections::BTreeSet<String>>) -> String {
    match scope {
        Some(records) => format!(
            "only the records of the part: {} linked or referring to them (Part scope)",
            records.len()
        ),
        None => "no record is linked to the part (link-part): the records of the whole project"
            .to_owned(),
    }
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(directory) = path.parent() {
        std::fs::create_dir_all(directory)
            .map_err(|error| format!("cannot make the folder {}: {error}", directory.display()))?;
    }
    std::fs::write(path, bytes).map_err(|error| format!("cannot write {}: {error}", path.display()))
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

/// The warrant of a submission: what is submitted, for whom and at which level, with the lines
/// to sign. Nothing here is a date of the day or the name of a person.
fn warrant_fields(target: &PackageTarget) -> Vec<(String, String)> {
    let supplier = if target.supplier.is_empty() {
        "-"
    } else {
        target.supplier.as_str()
    };
    [
        ("Part number", target.part_number.as_str()),
        ("Part name", target.part_name.as_str()),
        ("Revision of the submission", target.revision.as_str()),
        ("Customer", target.customer.as_str()),
        ("Supplier", supplier),
        ("Submission", target.submission.as_str()),
        ("Level of submission", target.level.as_str()),
        ("Reason for submission", target.reason.as_str()),
    ]
    .iter()
    .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
    .collect()
}

fn warrant(target: &PackageTarget, header: &[(String, String)]) -> (String, Vec<u8>) {
    let fields = warrant_fields(target);
    let declaration = "The supplier affirms that the results of this submission are in the documents of the submission, that they were made from the production process described in them, and that the parts conform to the requirements of the drawing and of the customer.";
    let mut text = String::from("# Part Submission Warrant\n\n| Document control | |\n|---|---|\n");
    for (name, value) in header {
        text.push_str(&format!("| {name} | {} |\n", value.replace('|', "\\|")));
    }
    text.push('\n');
    for (name, value) in &fields {
        text.push_str(&format!("- {name}: {value}\n"));
    }
    text.push_str(&format!(
        "\n{declaration}\n\nSigned by the supplier: ______________________\n"
    ));
    let mut doc = Document::new("Part Submission Warrant");
    doc.title("Part Submission Warrant");
    doc.pairs(header);
    doc.pairs(&fields);
    doc.paragraph(declaration);
    doc.signatures(&[
        "Authorized signature of the supplier".to_owned(),
        "Name and title".to_owned(),
        "Date".to_owned(),
    ]);
    (text, doc.finish())
}

impl DemoApp {
    /// The elements of a submission whose document the level asks for and that is neither given
    /// nor made from the records (nothing when it is not a submission).
    pub fn ppap_lacking(&mut self, submission: &str) -> Vec<String> {
        let Ok(page) = self.page("ppap", Some(submission)) else {
            return Vec::new();
        };
        page.findings
            .into_iter()
            .find(|finding| {
                finding
                    .title
                    .starts_with(&format!("{submission} still lacks"))
            })
            .map(|finding| finding.items)
            .unwrap_or_default()
    }

    /// The folder the documents of a PPAP submission are made in when none is named.
    pub fn ppap_folder(&self, target: &PackageTarget) -> String {
        format!("{}/PPAP_{}", self.documents_folder(), target.submission)
    }

    /// Makes the documents of a submission, for its level, in `folder`.
    pub fn make_ppap(&mut self, id: &str, folder: Option<&str>) -> Result<String, String> {
        let target = self.package_target(id)?;
        let scope = self.part_scope(&target)?;
        let said = scope_said(&scope);
        self.document_scope = scope;
        let made = self.make_ppap_for(target, folder);
        self.document_scope = None;
        made.map(|text| format!("{said}\n{text}"))
    }

    fn make_ppap_for(
        &mut self,
        target: PackageTarget,
        folder: Option<&str>,
    ) -> Result<String, String> {
        let folder = folder.map_or_else(|| self.ppap_folder(&target), str::to_owned);
        let root = Path::new(&folder);
        let page = self.page("ppap", Some(&target.submission))?;
        let Some(elements) = page
            .tables
            .iter()
            .find(|table| table.title.starts_with("The 18 elements of"))
        else {
            return Err(format!("{} has no elements", target.submission));
        };

        let controls = self.document_controls()?;
        let warrant_header = controls.block(&warrant_form());
        let mut index = vec![vec![
            "No".to_owned(),
            "Element".to_owned(),
            "The level asks".to_owned(),
            "Now".to_owned(),
            "In submission".to_owned(),
            "Where it comes from".to_owned(),
            "File".to_owned(),
        ]];
        let mut said = Vec::new();
        let mut submitted = Vec::new();
        let (mut made, mut provided, mut missing) = (0, 0, 0);
        for row in &elements.rows {
            let cells = row.cells.iter().map(cell_text).collect::<Vec<_>>();
            let number = cells
                .get(1)
                .and_then(|n| n.parse::<usize>().ok())
                .unwrap_or(0);
            let Some(element) = ELEMENTS.get(number.wrapping_sub(1)) else {
                continue;
            };
            let (asks, now, included, given) = (&cells[3], &cells[4], &cells[5], &cells[6]);
            let to_customer = now == "Submit to customer" && included != "no";
            let place = if to_customer {
                "Submit_to_customer"
            } else {
                "Retained"
            };
            let stem = format!("{number:02}_{}", file_stem(element.name));
            let (source, file) = if now == "Not applicable" {
                ("not applicable".to_owned(), String::new())
            } else if !given.is_empty() {
                let from = Path::new(given.as_str());
                if from.is_file() {
                    let name = from
                        .file_name()
                        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                    let to = format!("Provided/{number:02}_{name}");
                    let bytes = std::fs::read(from)
                        .map_err(|error| format!("cannot read {given}: {error}"))?;
                    write(&root.join(&to), &bytes)?;
                    provided += 1;
                    (format!("a document given for it ({given})"), to)
                } else {
                    missing += 1;
                    (
                        format!("the file {given} was not found: set the file again"),
                        String::new(),
                    )
                }
            } else if element.key == "psw" {
                let (text, pdf) = warrant(&target, &warrant_header);
                let base = format!("{place}/{stem}");
                write(&root.join(format!("{base}.md")), text.as_bytes())?;
                write(&root.join(format!("{base}.pdf")), &pdf)?;
                made += 1;
                submitted.push((
                    number,
                    element.name.to_owned(),
                    None,
                    warrant_header.clone(),
                ));
                ("made from the submission".to_owned(), format!("{base}.pdf"))
            } else if let Some(template) = PPAP_ELEMENT_DOCUMENTS
                .iter()
                .find(|template| template.id == element.key)
            {
                let document = self.document_made(template)?;
                let base = format!("{place}/{stem}");
                write(&root.join(format!("{base}.md")), document.text.as_bytes())?;
                write(&root.join(format!("{base}.pdf")), &document.pdf)?;
                made += 1;
                if to_customer {
                    submitted.push((
                        number,
                        element.name.to_owned(),
                        Some(document.parts),
                        document.header.clone(),
                    ));
                }
                (
                    format!(
                        "made from the records ({}), {} records",
                        template.pages().join(", "),
                        document.records
                    ),
                    format!("{base}.pdf"),
                )
            } else {
                missing += 1;
                (
                    format!("to bring: {}", to_bring(element.key)),
                    String::new(),
                )
            };
            said.push(format!("  {number:02} {}: {source}", element.name));
            index.push(vec![
                number.to_string(),
                element.name.to_owned(),
                asks.clone(),
                now.clone(),
                included.clone(),
                source,
                file,
            ]);
        }
        write(&root.join("PPAP_Index.csv"), register(&index).as_bytes())?;

        // One PDF of what is made and is to be submitted: the index, then each element.
        let mut binder = Document::landscape("PPAP");
        binder.title(&format!(
            "PPAP submission {} level {}",
            target.submission, target.level
        ));
        binder.pairs(&[
            (
                "Part".to_owned(),
                format!("{} {}", target.part_number, target.part_name),
            ),
            ("Customer".to_owned(), target.customer.clone()),
            ("Supplier".to_owned(), target.supplier.clone()),
            ("Revision".to_owned(), target.revision.clone()),
            ("Reason".to_owned(), target.reason.clone()),
        ]);
        binder.heading("The 18 elements");
        binder.table(&index[0], &index[1..]);
        for (number, name, parts, header) in &submitted {
            binder.page_break();
            binder.heading(&format!("{number:02} {name}"));
            binder.pairs(header);
            match parts {
                Some(parts) => draw_tables(&mut binder, parts),
                None => {
                    binder.pairs(&warrant_fields(&target));
                    binder.signatures(&[
                        "Authorized signature of the supplier".to_owned(),
                        "Name and title".to_owned(),
                        "Date".to_owned(),
                    ]);
                }
            }
        }
        write(
            &root.join(format!("PPAP_{}_Binder.pdf", target.submission)),
            &binder.finish(),
        )?;
        self.write_made_for(root)?;
        Ok(format!(
            "made the PPAP documents of {} for level {} in {folder}: {made} made from the records, {provided} given and copied, {missing} to bring; PPAP_Index.csv and PPAP_{}_Binder.pdf (what is to be submitted)\n{}",
            target.submission,
            target.level,
            target.submission,
            said.join("\n")
        ))
    }
}
