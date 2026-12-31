//! The document control block of an official form: which form it is, what it is called, the
//! process of the quality management system it belongs to, its revision, when it was issued and
//! last revised, who issued, reviewed and approved it, and its status. None of it is written by
//! the templates: it is read from the controlled document records of the application (the
//! register Documents, with its revisions and approvals), so each issue, revision and approval
//! is a recorded command with its place in the history. A form with no record shows what it
//! lacks; `register-forms` makes the records of all the forms, to be filled in as they are
//! issued. The block carries no date of the day.

use super::project_documents::{
    cell_text, Template, MEDICAL_DOCUMENTS, PPAP_ELEMENT_DOCUMENTS, TEMPLATES,
};
use super::*;
use crate::ppap_model::ELEMENTS;
use crate::view_model::Table;

/// An official form of the application: its code, its name and its process of the QMS.
#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    pub code: String,
    pub title: String,
    pub process: &'static str,
}

fn process_of(key: &str) -> &'static str {
    match key {
        "charter" | "deliverables" => "Project management",
        "changes" | "engineering_change_documents" => "Change management",
        "requirements" | "assessment" | "customer_specific_requirements" => {
            "Product planning and requirements"
        }
        "architecture" | "concepts" | "dfmea" | "bom" | "drawings" | "design_records" => {
            "Product design and development"
        }
        "process"
        | "pfmea"
        | "controlplan"
        | "process_flow_diagram"
        | "control_plan"
        | "checking_aids" => "Process design and development",
        "validation"
        | "testplans"
        | "msa"
        | "dimensional_results"
        | "material_performance_test_results"
        | "initial_process_studies"
        | "qualified_laboratory_documentation" => "Product and process validation",
        "improvement" => "Continual improvement",
        "psw" => "Product approval (PPAP)",
        "md_description" | "md_inputs_outputs" | "md_plan" | "md_changes" => {
            "Design and development"
        }
        "md_risk" => "Risk management",
        "md_verification" | "md_validation" => "Design verification and validation",
        "md_transfer" | "md_master_record" => "Design transfer and production",
        "md_equipment" => "Infrastructure and measuring equipment",
        "md_traceability" => "Labelling, packaging and traceability",
        "md_postmarket" => "Feedback, complaints and improvement",
        _ => "Quality management",
    }
}

/// The form a template makes: documents of a project are FRM-PD-nn by their place in the set,
/// documents of a PPAP submission FRM-PP-nn by the number of the element.
pub fn form_of(template: &Template) -> Form {
    if template.id.starts_with("md_") {
        let at = MEDICAL_DOCUMENTS
            .iter()
            .position(|candidate| candidate.id == template.id)
            .map_or(0, |at| at + 1);
        return Form {
            code: format!("FRM-MD-{at:02}"),
            title: template.title.to_owned(),
            process: process_of(template.id),
        };
    }
    if template.phase.is_empty() {
        let number = ELEMENTS
            .iter()
            .find(|element| element.key == template.id)
            .map_or(0, |element| element.number);
        Form {
            code: format!("FRM-PP-{number:02}"),
            title: template.title.to_owned(),
            process: process_of(template.id),
        }
    } else {
        let at = TEMPLATES
            .iter()
            .position(|candidate| candidate.id == template.id)
            .map_or(0, |at| at + 1);
        Form {
            code: format!("FRM-PD-{at:02}"),
            title: template.title.to_owned(),
            process: process_of(template.id),
        }
    }
}

/// The warrant of a PPAP submission, which no template makes from records.
pub fn warrant_form() -> Form {
    Form {
        code: "FRM-PP-18".to_owned(),
        title: "Part Submission Warrant".to_owned(),
        process: process_of("psw"),
    }
}

/// Every official form: the documents of a project, then those of a PPAP submission.
pub fn all_forms() -> Vec<Form> {
    TEMPLATES
        .iter()
        .chain(PPAP_ELEMENT_DOCUMENTS.iter())
        .chain(MEDICAL_DOCUMENTS.iter())
        .map(form_of)
        .chain(std::iter::once(warrant_form()))
        .chain(super::outgoing::outgoing_forms())
        .collect()
}

#[derive(Clone, Debug, Default)]
struct Controlled {
    id: String,
    code: String,
    revision: String,
    responsible: String,
    status: String,
    process: String,
    classification: String,
    /// (revision, date, author), in the order of the records.
    revisions: Vec<(String, String, String)>,
    /// (step, person, date, outcome).
    approvals: Vec<(String, String, String, String)>,
}

/// The controlled documents as the records say now.
#[derive(Clone, Debug, Default)]
pub struct Controls {
    documents: Vec<Controlled>,
}

fn column(table: &Table, name: &str) -> Option<usize> {
    table.columns.iter().position(|column| column == name)
}

fn last_column(table: &Table, name: &str) -> Option<usize> {
    table.columns.iter().rposition(|column| column == name)
}

/// The identity at the start of "q-0041 The controlled document".
fn id_of(cell: &str) -> &str {
    cell.split_whitespace().next().unwrap_or("")
}

impl Controls {
    /// The status of a form with a record, or what lacks.
    pub fn status_of(&self, form: &Form) -> String {
        self.find(form)
            .map_or_else(|| "not registered".to_owned(), |found| found.status.clone())
    }

    pub fn revision_of(&self, form: &Form) -> String {
        self.find(form)
            .map(Self::revision)
            .filter(|revision| !revision.is_empty())
            .unwrap_or_else(|| "-".to_owned())
    }

    /// How the form is classified, in words; "not classified" when nobody has said.
    pub fn classification_of(&self, form: &Form) -> String {
        self.find(form)
            .map(|found| found.classification.clone())
            .filter(|said| !said.is_empty())
            .unwrap_or_else(|| "not classified".to_owned())
    }

    pub fn registered(&self, form: &Form) -> bool {
        self.find(form).is_some()
    }

    fn find(&self, form: &Form) -> Option<&Controlled> {
        self.documents.iter().find(|found| found.code == form.code)
    }

    fn revision(found: &Controlled) -> String {
        if !found.revision.is_empty() {
            return found.revision.clone();
        }
        found
            .revisions
            .iter()
            .max_by(|a, b| a.1.cmp(&b.1))
            .map(|latest| latest.0.clone())
            .unwrap_or_default()
    }

    /// The block of the form: the fields in the order of the official layout.
    pub fn block(&self, form: &Form) -> Vec<(String, String)> {
        let dash = |text: String| {
            if text.is_empty() {
                "-".to_owned()
            } else {
                text
            }
        };
        let found = self.find(form);
        let revisions = found.map(|found| found.revisions.as_slice()).unwrap_or(&[]);
        let issued = revisions
            .iter()
            .filter(|revision| !revision.1.is_empty())
            .map(|revision| revision.1.clone())
            .min()
            .unwrap_or_default();
        let revised = revisions
            .iter()
            .filter(|revision| !revision.1.is_empty())
            .map(|revision| revision.1.clone())
            .max()
            .unwrap_or_default();
        let issued_by = found
            .map(|found| found.responsible.clone())
            .filter(|who| !who.is_empty())
            .or_else(|| {
                revisions
                    .iter()
                    .find(|revision| !revision.2.is_empty())
                    .map(|revision| revision.2.clone())
            })
            .unwrap_or_default();
        let step = |wanted: &str| {
            found
                .and_then(|found| {
                    found
                        .approvals
                        .iter()
                        .rev()
                        .find(|(step, _, _, outcome)| step == wanted && outcome == "approved")
                })
                .map(
                    |(_, person, date, _)| match (person.is_empty(), date.is_empty()) {
                        (true, true) => "approved".to_owned(),
                        (false, true) => person.clone(),
                        (true, false) => date.clone(),
                        (false, false) => format!("{person}, {date}"),
                    },
                )
                .unwrap_or_default()
        };
        let process = found
            .map(|found| found.process.clone())
            .filter(|process| !process.is_empty())
            .unwrap_or_else(|| form.process.to_owned());
        vec![
            ("Form".to_owned(), form.code.clone()),
            ("Document".to_owned(), form.title.clone()),
            ("QMS process".to_owned(), process),
            (
                "Revision".to_owned(),
                found.map_or_else(|| "-".to_owned(), |found| dash(Self::revision(found))),
            ),
            ("Issue date".to_owned(), dash(issued)),
            ("Revision date".to_owned(), dash(revised)),
            ("Issued by".to_owned(), dash(issued_by)),
            ("Reviewed by".to_owned(), dash(step("review"))),
            ("Approved by".to_owned(), dash(step("approval"))),
            (
                "Status".to_owned(),
                found.map_or_else(
                    || "not registered: register-forms makes the record".to_owned(),
                    |found| dash(found.status.clone()),
                ),
            ),
            ("Classification".to_owned(), self.classification_of(form)),
        ]
    }
}

impl DemoApp {
    /// The controlled documents, their revisions and approvals, as the records say now.
    pub fn document_controls(&mut self) -> Result<Controls, String> {
        // The documents are read from their records: the table of the page shows only the first
        // fields, so the process and the classification would be missed.
        self.ensure_metadata_registered()?;
        let mut documents = rows(&self.query_quality("registry.document", None, None)?);
        documents.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        let revisions = self.page("qmsdocuments", None)?;
        let approvals = self.page("qmsapprovals", None)?;
        let mut found: Vec<Controlled> = documents
            .iter()
            .map(|row| {
                let text = |name: &str| row.text(name).unwrap_or_default();
                Controlled {
                    id: row.id.clone(),
                    code: text("code"),
                    revision: text("revision"),
                    responsible: text("owner"),
                    status: text("status"),
                    process: id_of_or_name(&text("process")),
                    classification: match text("classification").as_str() {
                        "not_classified" => String::new(),
                        said => said.replace('_', " "),
                    },
                    ..Controlled::default()
                }
            })
            .collect();
        if let Some(table) = revisions.tables.first() {
            let (doc, revision, date, author) = (
                column(table, "Document"),
                column(table, "Revision"),
                column(table, "Date"),
                column(table, "Author"),
            );
            for row in &table.rows {
                let text = |index: Option<usize>| {
                    index
                        .and_then(|index| row.cells.get(index))
                        .map(cell_text)
                        .unwrap_or_default()
                };
                let id = text(doc);
                if let Some(target) = found.iter_mut().find(|d| d.id == id_of(&id)) {
                    target
                        .revisions
                        .push((text(revision), text(date), text(author)));
                }
            }
        }
        if let Some(table) = approvals.tables.first() {
            let (doc, step, person, date, outcome) = (
                column(table, "Document"),
                last_column(table, "Step"),
                column(table, "Person"),
                column(table, "Date"),
                column(table, "Outcome"),
            );
            for row in &table.rows {
                let text = |index: Option<usize>| {
                    index
                        .and_then(|index| row.cells.get(index))
                        .map(cell_text)
                        .unwrap_or_default()
                };
                let id = text(doc);
                if let Some(target) = found.iter_mut().find(|d| d.id == id_of(&id)) {
                    target
                        .approvals
                        .push((text(step), text(person), text(date), text(outcome)));
                }
            }
        }
        Ok(Controls { documents: found })
    }

    /// Whether the record is a controlled document that is released: a released document is
    /// not corrected, it is revised (its status goes back to in review, a revision is recorded,
    /// reviewed and approved, and it is released again).
    pub fn is_released_document(&mut self, id: &str) -> bool {
        let Ok(page) = self.page("documents", None) else {
            return false;
        };
        let Some(table) = page.tables.first() else {
            return false;
        };
        let status = column(table, "Status");
        table
            .rows
            .iter()
            .find(|row| row.id == id)
            .zip(status)
            .is_some_and(|(row, at)| {
                row.cells.get(at).map(cell_text).as_deref() == Some("released")
            })
    }

    /// The commands that register the forms that have no record yet.
    pub fn form_commands(&mut self) -> Result<Vec<Vec<String>>, String> {
        let controls = self.document_controls()?;
        Ok(all_forms()
            .into_iter()
            .filter(|form| !controls.registered(form))
            .map(|form| {
                vec![
                    "add-record".to_owned(),
                    "document".to_owned(),
                    form.title.clone(),
                    format!("--code={}", form.code),
                    "--kind=form".to_owned(),
                    format!("--process={}", form.process),
                    "--revision=A".to_owned(),
                ]
            })
            .collect())
    }
}

/// A process written as "q-0046 Name" is its name.
fn id_of_or_name(text: &str) -> String {
    let first = id_of(text);
    if first.starts_with("q-") {
        text[first.len()..].trim().to_owned()
    } else {
        text.to_owned()
    }
}
