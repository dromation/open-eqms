//! Project documents: the documents of a project, made from templates and the records, and
//! saved as files in a folder, one subfolder for each phase of the project. A document is a
//! text (`.md`) or a register (`.csv`), each with a PDF of the same content. The templates are
//! built in and general; what is written in a document is read from the pages of the
//! application, so it is what the records say. Nothing is stored in the container and the
//! documents carry no date of the day, so making them again gives the same files.

use super::form_control::{all_forms, form_of, Form};
use super::*;
use crate::pdf::Document;
use crate::registers_model::RegisterKind;
use crate::view_model::{Cell, DetailPanel, Kpi, Page, PageAction, Table, TableRow, Tone};
use std::path::{Path, PathBuf};

/// The folder the documents go to when none is named, beside the project file.
pub const DEFAULT_FOLDER: &str = "project-documents";

/// The register that says where the project keeps its files.
pub(super) const PROJECT_FOLDER_TYPE: &str = "registry.project_folder";

/// The list of the documents of a whole set, in the folder itself.
const INDEX_FILE: &str = "Document_Index.csv";

/// Which record of the application stands in which document, one line for each.
const LINKS_FILE: &str = "Document_Records.csv";

/// A page of the application and which of its tables a document takes (`None`: all of them).
type Source = (&'static str, Option<usize>);

pub struct Template {
    pub id: &'static str,
    /// The folder of the phase.
    pub phase: &'static str,
    /// The name of the file, without its extension.
    pub file: &'static str,
    pub title: &'static str,
    pub purpose: &'static str,
    /// A register (one table as `.csv`) or a text with its tables (`.md`).
    pub csv: bool,
    sources: &'static [Source],
}

impl Template {
    pub(super) fn extension(&self) -> &'static str {
        if self.csv {
            "csv"
        } else {
            "md"
        }
    }

    /// The pages the document reads.
    pub fn pages(&self) -> Vec<&'static str> {
        self.sources.iter().map(|(page, _)| *page).collect()
    }
}

pub const TEMPLATES: [Template; 17] = [
    Template {
        id: "charter",
        phase: "00_Project_Management",
        file: "Project_Charter",
        title: "Project charter",
        purpose: "What the project is, who works on it, when, with what and what can go wrong.",
        csv: false,
        sources: &[
            ("projects", Some(0)),
            ("projectteam", Some(0)),
            ("projectplanning", Some(0)),
            ("projectresources", Some(0)),
            ("projectrisks", Some(0)),
        ],
    },
    Template {
        id: "deliverables",
        phase: "00_Project_Management",
        file: "APQP_Deliverables",
        title: "Deliverables of the phases",
        purpose: "What each phase must deliver, who is responsible and how far it is.",
        csv: true,
        sources: &[("apqp", Some(0))],
    },
    Template {
        id: "changes",
        phase: "00_Project_Management",
        file: "Engineering_Changes",
        title: "Engineering changes",
        purpose: "Every change of the design with who asked for it and whether it is approved.",
        csv: true,
        sources: &[("engineeringchanges", Some(0))],
    },
    Template {
        id: "requirements",
        phase: "01_APQP_Planning",
        file: "Requirements_Register",
        title: "Requirements register",
        purpose: "All requirements with priority, source, status and what covers each of them.",
        csv: true,
        sources: &[("requirements", Some(0))],
    },
    Template {
        id: "assessment",
        phase: "01_APQP_Planning",
        file: "Strategic_Assessment",
        title: "Strategic assessment",
        purpose: "The strengths, weaknesses, opportunities and threats, the outer factors, and the rules and standards that apply.",
        csv: false,
        sources: &[("swot", None), ("pestel", None), ("compliance", Some(0))],
    },
    Template {
        id: "architecture",
        phase: "02_APQP_Product_Design",
        file: "System_Architecture",
        title: "System architecture",
        purpose: "The parts of the product, how they connect, and the characteristics that matter.",
        csv: false,
        sources: &[
            ("designelements", Some(0)),
            ("interfaces", Some(0)),
            ("systemchars", Some(0)),
        ],
    },
    Template {
        id: "concepts",
        phase: "02_APQP_Product_Design",
        file: "Concept_Selection",
        title: "Concept selection",
        purpose: "The concepts that were compared and the decision taken for each.",
        csv: false,
        sources: &[("concepts", Some(0))],
    },
    Template {
        id: "dfmea",
        phase: "02_APQP_Product_Design",
        file: "DFMEA",
        title: "Design FMEA",
        purpose: "What can fail in the design, why, how it is prevented and detected, and what is done about it.",
        csv: false,
        sources: &[("dfmea", Some(0))],
    },
    Template {
        id: "bom",
        phase: "02_APQP_Product_Design",
        file: "Engineering_BOM",
        title: "Engineering bill of materials",
        purpose: "The items the product is made of, one list for each product.",
        csv: false,
        sources: &[("designbom", None)],
    },
    Template {
        id: "drawings",
        phase: "02_APQP_Product_Design",
        file: "Drawing_List",
        title: "Drawing list",
        purpose: "The drawings with their numbers, revisions and status.",
        csv: true,
        sources: &[("drawings", Some(0))],
    },
    Template {
        id: "process",
        phase: "03_APQP_Process_Design",
        file: "Process_Plan",
        title: "Process plan",
        purpose: "The steps of the process in order, with what is made or checked at each, and what the process needs.",
        csv: false,
        sources: &[("processflow", Some(0)), ("productionbom", Some(0))],
    },
    Template {
        id: "pfmea",
        phase: "03_APQP_Process_Design",
        file: "PFMEA",
        title: "Process FMEA",
        purpose: "What can fail in the process, why, how it is prevented and detected, and what is done about it.",
        csv: false,
        sources: &[("pfmea", Some(0))],
    },
    Template {
        id: "controlplan",
        phase: "03_APQP_Process_Design",
        file: "Control_Plan",
        title: "Control plan",
        purpose: "For every characteristic of the process how it is controlled, how often and what to do when it is not right.",
        csv: true,
        sources: &[("processctrl", Some(0))],
    },
    Template {
        id: "validation",
        phase: "04_APQP_Validation",
        file: "Verification_and_Validation",
        title: "Verification and validation",
        purpose: "What is checked, by which method, when and with what result, and the plans for verification and validation.",
        csv: false,
        sources: &[
            ("developmentcontrols", Some(0)),
            ("verificationplans", Some(0)),
            ("validationplans", Some(0)),
        ],
    },
    Template {
        id: "testplans",
        phase: "04_APQP_Validation",
        file: "Test_Plans",
        title: "Test plans",
        purpose: "The tests with their methods, standards, sample sizes and equipment.",
        csv: true,
        sources: &[("testplans", Some(0))],
    },
    Template {
        id: "improvement",
        phase: "05_APQP_Improvement",
        file: "Improvements_and_Lessons",
        title: "Improvements and lessons learned",
        purpose: "What is to be improved, what was learned and the actions that follow.",
        csv: false,
        sources: &[
            ("improvement", Some(0)),
            ("learningcases", Some(0)),
            ("actions", Some(0)),
        ],
    },
    // Last, so that the form codes of the others stay what they were.
    Template {
        id: "business_case",
        phase: "00_Project_Management",
        file: "Business_Case",
        title: "Business case",
        purpose: "Why the project, which options, whether it sells, whether it can be paid for and delivered (the five cases). Cost and break-even figures are estimates from what was entered, not verified costs: break-even pieces are the fixed costs divided by the price less the cost of a piece.",
        csv: false,
        sources: &[
            ("projects", Some(0)),
            ("swot", None),
            ("concepts", Some(0)),
            ("prospects", Some(0)),
            ("quotations", Some(0)),
            ("contracts", Some(0)),
            ("suppliers", Some(0)),
            ("costmodels", None),
            ("budgets", Some(0)),
            ("investments", Some(0)),
            ("projectplanning", Some(0)),
            ("projectteam", Some(0)),
            ("projectrisks", Some(0)),
        ],
    },
];

/// The case of a business case that a page of its sources answers.
fn case_of(page: &str) -> &'static str {
    match page {
        "projects" | "swot" => "Strategic case",
        "concepts" => "Economic case",
        "prospects" | "quotations" | "contracts" | "suppliers" => "Commercial case",
        "costmodels" | "budgets" | "investments" => "Financial case",
        _ => "Management case",
    }
}

/// The documents of a PPAP submission that are made from the records, by the key of the PPAP
/// element they answer. They are no part of the set of the project documents.
pub const PPAP_ELEMENT_DOCUMENTS: [Template; 13] = [
    Template {
        id: "design_records",
        phase: "",
        file: "Design_Records",
        title: "Design records",
        purpose: "The drawings and the bill of materials of the part.",
        csv: false,
        sources: &[("drawings", Some(0)), ("designbom", None)],
    },
    Template {
        id: "engineering_change_documents",
        phase: "",
        file: "Engineering_Change_Documents",
        title: "Engineering change documents",
        purpose: "The changes of the design with who asked for them and whether they are approved.",
        csv: false,
        sources: &[("engineeringchanges", Some(0))],
    },
    Template {
        id: "dfmea",
        phase: "",
        file: "Design_FMEA",
        title: "Design FMEA",
        purpose: "What can fail in the design, why, how it is prevented and detected.",
        csv: false,
        sources: &[("dfmea", Some(0))],
    },
    Template {
        id: "process_flow_diagram",
        phase: "",
        file: "Process_Flow",
        title: "Process flow",
        purpose: "The steps of the process in order, and what the process needs.",
        csv: false,
        sources: &[("processflow", Some(0)), ("productionbom", Some(0))],
    },
    Template {
        id: "pfmea",
        phase: "",
        file: "Process_FMEA",
        title: "Process FMEA",
        purpose: "What can fail in the process, why, how it is prevented and detected.",
        csv: false,
        sources: &[("pfmea", Some(0))],
    },
    Template {
        id: "control_plan",
        phase: "",
        file: "Control_Plan",
        title: "Control plan",
        purpose: "How every characteristic of the process and of the product is controlled.",
        csv: false,
        sources: &[("processctrl", Some(0)), ("productcontrols", Some(0))],
    },
    Template {
        id: "msa",
        phase: "",
        file: "MSA_Studies",
        title: "Measurement system analysis studies",
        purpose: "The studies of the measuring systems and their calibration.",
        csv: false,
        sources: &[("msa", Some(0)), ("calibration", Some(0))],
    },
    Template {
        id: "dimensional_results",
        phase: "",
        file: "Dimensional_Results",
        title: "Dimensional results",
        purpose: "The checks of samples and the measured values of the characteristics.",
        csv: false,
        sources: &[("testresults", None), ("spc", Some(0))],
    },
    Template {
        id: "material_performance_test_results",
        phase: "",
        file: "Test_Results",
        title: "Material and performance test results",
        purpose: "The test plans, verification and validation, and what the tests found.",
        csv: false,
        sources: &[
            ("testplans", Some(0)),
            ("verificationplans", Some(0)),
            ("validationplans", Some(0)),
            ("developmentcontrols", Some(0)),
            ("testresults", None),
        ],
    },
    Template {
        id: "initial_process_studies",
        phase: "",
        file: "Initial_Process_Studies",
        title: "Initial process studies",
        purpose: "The capability of the characteristics from their measured values.",
        csv: false,
        sources: &[("spc", Some(0))],
    },
    Template {
        id: "qualified_laboratory_documentation",
        phase: "",
        file: "Laboratory_Documentation",
        title: "Laboratory documentation",
        purpose: "The equipment, its calibration and certificates.",
        csv: false,
        sources: &[("calibration", Some(0))],
    },
    Template {
        id: "checking_aids",
        phase: "",
        file: "Checking_Aids",
        title: "Checking aids",
        purpose: "The gauges, tools and moulds that were validated, and their calibration.",
        csv: false,
        sources: &[("toolvalidation", Some(0)), ("calibration", Some(0))],
    },
    Template {
        id: "customer_specific_requirements",
        phase: "",
        file: "Customer_Specific_Requirements",
        title: "Compliance with customer-specific requirements",
        purpose: "The requirements and the evidence that they are met.",
        csv: false,
        sources: &[("requirements", Some(0)), ("compliance", Some(0))],
    },
];

/// The documents of the file of a medical device, from the records, by the clauses of ISO 13485,
/// ISO 14971 and the usual files of the regulations. Made by `make-medical-file`.
pub const MEDICAL_DOCUMENTS: [Template; 12] = [
    Template {
        id: "md_description",
        phase: ".",
        file: "Device_Description_and_Intended_Use",
        title: "Device description and intended use",
        purpose: "What the device is, what it is for, the requirements and the rules and standards that apply (ISO 13485 7.3.3, MDR Annex II, 21 CFR 820.30(c)).",
        csv: false,
        sources: &[("requirements", Some(0)), ("compliance", Some(0)), ("designelements", Some(0))],
    },
    Template {
        id: "md_plan",
        phase: ".",
        file: "Design_and_Development_Plan",
        title: "Design and development plan",
        purpose: "The stages of the design, who is responsible and when (ISO 13485 7.3.2).",
        csv: false,
        sources: &[("projects", Some(0)), ("projectplanning", Some(0)), ("apqp", Some(0)), ("projectteam", Some(0))],
    },
    Template {
        id: "md_inputs_outputs",
        phase: ".",
        file: "Design_Inputs_and_Outputs",
        title: "Design inputs and outputs",
        purpose: "The requirements the design answers, and the drawings, bill of materials and characteristics that come out of it (ISO 13485 7.3.3, 7.3.4).",
        csv: false,
        sources: &[("requirements", Some(0)), ("drawings", Some(0)), ("designbom", None), ("systemchars", Some(0))],
    },
    Template {
        id: "md_risk",
        phase: ".",
        file: "Risk_Management_File",
        title: "Risk management file",
        purpose: "The hazards, the failure modes with their effects and risk, the controls and the actions, and the residual risk (ISO 14971).",
        csv: false,
        sources: &[("riskmatrix", None), ("dfmea", Some(0)), ("pfmea", Some(0)), ("actions", Some(0)), ("safety", None)],
    },
    Template {
        id: "md_verification",
        phase: ".",
        file: "Design_Verification",
        title: "Design verification",
        purpose: "The plans and results that show the outputs meet the inputs (ISO 13485 7.3.6).",
        csv: false,
        sources: &[("verificationplans", Some(0)), ("testplans", Some(0)), ("testresults", None)],
    },
    Template {
        id: "md_validation",
        phase: ".",
        file: "Design_Validation",
        title: "Design validation",
        purpose: "The plans and results that show the device meets the needs of the user and the intended use (ISO 13485 7.3.7).",
        csv: false,
        sources: &[("validationplans", Some(0)), ("validationtests", None), ("qualification", Some(0))],
    },
    Template {
        id: "md_transfer",
        phase: ".",
        file: "Design_Transfer",
        title: "Design transfer",
        purpose: "How the design is passed to production: the process, its controls, the process bill of materials and the instructions (ISO 13485 7.3.8).",
        csv: false,
        sources: &[("processflow", Some(0)), ("processctrl", Some(0)), ("productionbom", Some(0)), ("instructions", Some(0))],
    },
    Template {
        id: "md_changes",
        phase: ".",
        file: "Design_Changes",
        title: "Design changes",
        purpose: "Every change of the design, its impact and whether it is approved (ISO 13485 7.3.9).",
        csv: false,
        sources: &[("engineeringchanges", Some(0)), ("changeimpact", None)],
    },
    Template {
        id: "md_master_record",
        phase: ".",
        file: "Device_Master_Record",
        title: "Device master record",
        purpose: "The specifications of the device and of its production: drawings, bill of materials, process and control plan (21 CFR 820.181).",
        csv: false,
        sources: &[("drawings", Some(0)), ("designbom", None), ("processctrl", Some(0)), ("productcontrols", Some(0)), ("packaging", Some(0))],
    },
    Template {
        id: "md_equipment",
        phase: ".",
        file: "Equipment_and_Measuring_Devices",
        title: "Equipment and measuring devices",
        purpose: "The equipment and tools that were validated, the calibration of the measuring devices and their maintenance (ISO 13485 6.3, 7.5.6, 7.6).",
        csv: false,
        sources: &[("calibration", Some(0)), ("toolvalidation", Some(0)), ("qualification", Some(0)), ("preventivemaintenance", Some(0)), ("maintenance", Some(0))],
    },
    Template {
        id: "md_traceability",
        phase: ".",
        file: "Labelling_Packaging_and_Traceability",
        title: "Labelling, packaging and traceability",
        purpose: "How the device is packed and labelled, and the lots that can be traced (ISO 13485 7.5.8, 7.5.9, UDI).",
        csv: false,
        sources: &[("packaging", Some(0)), ("inventory", None)],
    },
    Template {
        id: "md_postmarket",
        phase: ".",
        file: "Complaints_and_Post_Market_Surveillance",
        title: "Complaints and post-market surveillance",
        purpose: "Complaints, nonconformities and corrective and preventive actions after the device is on the market (ISO 13485 8.2.1, 8.2.2, 8.3, 8.5).",
        csv: false,
        sources: &[("claims", Some(0)), ("nonconformities", Some(0)), ("capa", Some(0)), ("audits", Some(0))],
    },
];

/// The tables a document takes: the title of the page, its description and the table.
pub(super) type Part = (String, String, Table);

/// What the records of a register table hold beyond its columns.
struct LeftOut {
    table: Table,
    heads: Vec<String>,
    values: Vec<Vec<String>>,
}

/// What a cell says in a document: a pill is its word, without the brackets of the screen.
pub(super) fn cell_text(cell: &Cell) -> String {
    match cell {
        Cell::Pill(text, _) => text.clone(),
        other => other.plain(),
    }
    .replace(['\n', '\r'], " ")
}

fn markdown_cell(cell: &Cell) -> String {
    cell_text(cell).replace('|', "\\|")
}

pub(super) fn csv_cell(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

fn markdown(template: &Template, parts: &[Part], header: &[(String, String)]) -> String {
    let mut text = format!("# {}\n\n{}\n", template.title, template.purpose);
    text.push_str("\n| Document control | |\n|---|---|\n");
    for (name, value) in header {
        text.push_str(&format!("| {name} | {} |\n", value.replace('|', "\\|")));
    }
    text.push_str(&format!(
        "\nMade by Open-EQMS from the records of the project. Read from: {}.\n",
        template.pages().join(", ")
    ));
    let mut headed = "";
    for (page, description, table) in parts {
        // A business case names each page once, however many tables it has.
        if !page.is_empty() && (template.id != "business_case" || page != headed) {
            text.push_str(&format!("\n## {page}\n"));
            if !description.is_empty() {
                text.push_str(&format!("\n{description}\n"));
            }
            headed = page;
        }
        if table.title != *page {
            text.push_str(&format!("\n### {}\n", table.title));
        }
        if table.rows.is_empty() {
            text.push_str("\nNothing recorded yet.\n");
            continue;
        }
        text.push_str(&format!("\n| {} |\n", table.columns.join(" | ")));
        text.push_str(&format!("|{}\n", "---|".repeat(table.columns.len())));
        for row in &table.rows {
            let cells = row.cells.iter().map(markdown_cell).collect::<Vec<_>>();
            text.push_str(&format!("| {} |\n", cells.join(" | ")));
        }
    }
    text
}

/// A register as the files of a spreadsheet: a mark of the encoding first, so that it opens
/// right with its letters.
fn register(parts: &[Part]) -> String {
    let mut text = String::from('\u{feff}');
    if let Some((_, _, table)) = parts.first() {
        let header = table
            .columns
            .iter()
            .map(|c| csv_cell(c))
            .collect::<Vec<_>>();
        text.push_str(&header.join(","));
        text.push('\n');
        for row in &table.rows {
            let cells = row
                .cells
                .iter()
                .map(|cell| csv_cell(&cell_text(cell)))
                .collect::<Vec<_>>();
            text.push_str(&cells.join(","));
            text.push('\n');
        }
    }
    text
}

fn paper(template: &Template, parts: &[Part], header: &[(String, String)]) -> Vec<u8> {
    // Many columns are read with the paper on its side.
    let widest = parts.iter().map(|(_, _, table)| table.columns.len()).max();
    let mut doc = if widest.unwrap_or(0) >= 8 {
        Document::landscape(template.title)
    } else {
        Document::new(template.title)
    };
    doc.title(template.title);
    doc.pairs(header);
    doc.paragraph(template.purpose);
    if template.id == "business_case" {
        let mut headed = "";
        for part in parts {
            if part.0.is_empty() || part.0 == headed {
                doc.heading(&part.2.title);
                draw_table(&mut doc, &part.2);
            } else {
                draw_tables(&mut doc, std::slice::from_ref(part));
                headed = &part.0;
            }
        }
    } else {
        draw_tables(&mut doc, parts);
    }
    doc.finish()
}

/// The pages and tables of a document, drawn in a PDF.
pub(super) fn draw_tables(doc: &mut Document, parts: &[Part]) {
    for (page, description, table) in parts {
        if !page.is_empty() {
            doc.heading(page);
        }
        if !description.is_empty() {
            doc.paragraph(description);
        }
        if table.title != *page {
            doc.heading(&table.title);
        }
        draw_table(doc, table);
    }
}

fn draw_table(doc: &mut Document, table: &Table) {
    if table.rows.is_empty() {
        doc.note("Nothing recorded yet.");
        return;
    }
    let rows = table
        .rows
        .iter()
        .map(|row| row.cells.iter().map(cell_text).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    doc.table(&table.columns, &rows);
}

/// The main file of a document as it would be written now, and the PDF of it.
pub(super) struct Made {
    pub(super) text: String,
    pub(super) pdf: Vec<u8>,
    pub(super) parts: Vec<Part>,
    /// The document control block, read from the controlled document records.
    pub(super) header: Vec<(String, String)>,
    pub(super) form: Form,
    pub(super) revision: String,
    pub(super) status: String,
    pub(super) records: usize,
    /// Which record stands in which table of the document.
    links: Vec<(String, String)>,
}

/// The place of the file of a document in a folder.
pub(super) fn path_of(folder: &Path, template: &Template, extension: &str) -> PathBuf {
    folder
        .join(template.phase)
        .join(format!("{}.{extension}", template.file))
}

impl DemoApp {
    /// Each document: its id and the file of it in a folder (the PDF is beside it).
    pub fn project_document_files() -> Vec<(&'static str, String)> {
        TEMPLATES
            .iter()
            .map(|template| {
                (
                    template.id,
                    format!(
                        "{}/{}.{}",
                        template.phase,
                        template.file,
                        template.extension()
                    ),
                )
            })
            .collect()
    }

    pub(super) fn document_parts(&mut self, template: &Template) -> Result<Vec<Part>, String> {
        let mut parts = Vec::new();
        for (id, which) in template.sources {
            let mut page = self.page(id, None)?;
            if template.id == "business_case" {
                page.title = format!("{}: {}", case_of(id), page.title);
            }
            let before = parts.len();
            for (at, table) in page.tables.iter().enumerate() {
                if which.is_none_or(|wanted| wanted == at) {
                    parts.push((page.title.clone(), page.description.clone(), table.clone()));
                }
            }
            // The documents of one part hold only the records that belong to it.
            if let Some(scope) = &self.document_scope {
                for part in &mut parts[before..] {
                    part.2.rows.retain(|row| scope.contains(&row.id));
                }
            }
            // A page with no table yet is still a part of the document, with nothing in it.
            if parts.len() == before {
                let empty = Table {
                    title: page.title.clone(),
                    columns: Vec::new(),
                    rows: Vec::new(),
                };
                parts.push((page.title.clone(), page.description.clone(), empty));
            }
        }
        Ok(parts)
    }

    /// Makes one document as its file and its PDF in the folder of its phase.
    pub(super) fn write_document(
        &mut self,
        folder: &Path,
        template: &Template,
    ) -> Result<Made, String> {
        let made = self.document_made(template)?;
        let main = path_of(folder, template, template.extension());
        if let Some(directory) = main.parent() {
            std::fs::create_dir_all(directory).map_err(|error| {
                format!("cannot make the folder {}: {error}", directory.display())
            })?;
        }
        for (path, bytes) in [
            (main, made.text.as_bytes()),
            (path_of(folder, template, "pdf"), made.pdf.as_slice()),
        ] {
            std::fs::write(&path, bytes)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        }
        Ok(made)
    }

    /// The document as the records say now, traced as the file in the folder is, so that the two
    /// are the same when what they say is the same.
    pub(super) fn document_made_like_on_disk(
        &mut self,
        template: &Template,
        folder: &str,
    ) -> Result<Made, String> {
        let on_disk = std::fs::read(path_of(Path::new(folder), template, "pdf")).ok();
        match on_disk.as_deref().and_then(crate::pdf::trace_in) {
            Some((source, position)) => {
                let again = |app: &mut Self| {
                    crate::pdf::traced(&source, position, || app.document_made(template))
                };
                // A file made for a recipient is compared with what that one gets now.
                match source
                    .split(" :: ")
                    .find_map(|word| word.strip_prefix("--for="))
                {
                    Some(to) if self.sent().is_none() => self.sending_to(to, again),
                    _ => again(self),
                }
            }
            None => self.document_made(template),
        }
    }

    /// What the records of a register table say beyond its columns: a table of those entries,
    /// the heads of the fields and what each row says in them. `None` when the table is not the
    /// list of a register on one of `pages`, or nothing is left out.
    fn left_out(&mut self, table: &Table, pages: &[&str]) -> Result<Option<LeftOut>, String> {
        let Some(register) = crate::registers_model::all_registers()
            .find(|register| register.title == table.title && pages.contains(&register.page))
        else {
            return Ok(None);
        };
        let head = |label: &'static str| label.trim_end_matches(" (YYYY-MM-DD)");
        let fields: Vec<_> = register
            .fields
            .iter()
            .filter(|field| {
                !table
                    .columns
                    .iter()
                    .any(|column| column == head(field.label))
            })
            .collect();
        let records = rows(&self.query_quality(register.type_name, None, None)?);
        let mut entries = Vec::new();
        let mut values = Vec::new();
        for row in &table.rows {
            let record = records.iter().find(|record| record.id == row.id);
            let said: Vec<String> = fields
                .iter()
                .map(|field| {
                    let Some(record) = record else {
                        return String::new();
                    };
                    let text = record.number(field.name).map_or_else(
                        || record.text(field.name).unwrap_or_default(),
                        |number| number.to_string(),
                    );
                    match field.kind {
                        RegisterKind::Choice(_) => text.replace('_', " "),
                        _ => text,
                    }
                })
                .collect();
            for (field, text) in fields.iter().zip(&said) {
                if !text.is_empty() {
                    entries.push(TableRow {
                        id: row.id.clone(),
                        cells: vec![
                            Cell::text(row.id.clone()),
                            Cell::text(head(field.label)),
                            Cell::text(text.clone()),
                        ],
                    });
                }
            }
            values.push(said);
        }
        if entries.is_empty() {
            return Ok(None);
        }
        Ok(Some(LeftOut {
            table: Table {
                title: format!("{}: the rest of each record", register.title),
                columns: ["ID", "Field", "Entry"].map(str::to_owned).to_vec(),
                rows: entries,
            },
            heads: fields
                .iter()
                .map(|field| head(field.label).to_owned())
                .collect(),
            values,
        }))
    }

    /// A page as a report or an export holds it: under the list of a register, the rest of
    /// each of its records.
    pub(super) fn with_whole_records(&mut self, page: &mut Page) -> Result<(), String> {
        let id = page.id.clone();
        let mut at = 0;
        while at < page.tables.len() {
            if let Some(rest) = self.left_out(&page.tables[at], &[&id])? {
                page.tables.insert(at + 1, rest.table);
                at += 1;
            }
            at += 1;
        }
        Ok(())
    }

    /// The parts of a document with the rest of the records after each register table, and the
    /// first part widened by those fields, as a spreadsheet takes it.
    fn with_the_rest(
        &mut self,
        template: &Template,
        parts: &[Part],
    ) -> Result<(Vec<Part>, Option<Part>), String> {
        let pages = template.pages();
        let mut full = Vec::new();
        let mut wide = parts.first().cloned();
        for (at, part) in parts.iter().enumerate() {
            full.push(part.clone());
            let Some(rest) = self.left_out(&part.2, &pages)? else {
                continue;
            };
            if at == 0 {
                if let Some(first) = wide.as_mut() {
                    first.2.columns.extend(rest.heads);
                    for (row, said) in first.2.rows.iter_mut().zip(rest.values) {
                        row.cells.extend(said.into_iter().map(Cell::text));
                    }
                }
            }
            // A part with no page name stands under the heading of the part before it.
            full.push((String::new(), String::new(), rest.table));
        }
        Ok((full, wide))
    }

    pub(super) fn document_made(&mut self, template: &Template) -> Result<Made, String> {
        let parts = self.document_parts(template)?;
        let (full, wide) = self.with_the_rest(template, &parts)?;
        let form = form_of(template);
        let controls = self.document_controls()?;
        let mut header = controls.block(&form);
        if let Some(sent) = self.sent() {
            header.push(("Made for".to_owned(), sent.note()));
        }
        let text = if template.csv {
            register(wide.as_slice())
        } else {
            markdown(template, &full, &header)
        };
        Ok(Made {
            text,
            pdf: paper(template, &full, &header),
            parts: full,
            revision: controls.revision_of(&form),
            status: controls.status_of(&form),
            header,
            form,
            records: parts.iter().map(|(_, _, table)| table.rows.len()).sum(),
            links: parts
                .iter()
                .flat_map(|(_, _, table)| {
                    table
                        .rows
                        .iter()
                        .map(|row| (table.title.clone(), row.id.clone()))
                })
                .collect(),
        })
    }

    /// The folder the project keeps its files in, as the newest record of the register
    /// `project-folder` says.
    pub fn project_folder(&self) -> Option<String> {
        let mut all = rows(&self.query_quality(PROJECT_FOLDER_TYPE, None, None).ok()?);
        all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        all.iter()
            .rev()
            .map(|row| row.text("path").unwrap_or_default())
            .find(|path| !path.trim().is_empty())
    }

    /// The folder of the files of a kind of program (`CAD`, `Spreadsheets`, ...) in the project
    /// folder.
    pub fn program_folder(&self, kind: &str) -> Option<PathBuf> {
        self.project_folder()
            .map(|folder| Path::new(&folder).join(crate::programs::subfolder(kind)))
    }

    /// The project folder when one is chosen, else the folder the documents were last made in,
    /// else the usual one.
    pub fn documents_folder(&self) -> String {
        // What is made for a narrower recipient never goes among the owner's files.
        if let Some(sent) = self.sent().filter(|sent| sent.to != "owner") {
            return sent.folder.clone();
        }
        self.project_folder()
            .or_else(|| self.documents_folder.clone())
            .unwrap_or_else(|| DEFAULT_FOLDER.to_owned())
    }

    /// Makes the documents (all, or the one named) as files in `folder`.
    pub fn make_documents(&mut self, folder: &str, only: Option<&str>) -> Result<String, String> {
        if let Some(id) = only {
            if !TEMPLATES.iter().any(|template| template.id == id) {
                return Err(format!(
                    "{id} is not a document; the documents are: {}",
                    TEMPLATES
                        .iter()
                        .map(|template| template.id)
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
        }
        let folder_path = Path::new(folder);
        let mut said = Vec::new();
        let mut files = 0;
        let mut documents = 0;
        let mut links = vec![vec![
            "Document".to_owned(),
            "Table".to_owned(),
            "Record".to_owned(),
        ]];
        let mut index = vec![vec![
            "Id".to_owned(),
            "Phase".to_owned(),
            "Document".to_owned(),
            "File".to_owned(),
            "Read from".to_owned(),
            "Records".to_owned(),
            "Form".to_owned(),
            "Revision".to_owned(),
            "Status".to_owned(),
        ]];
        for template in TEMPLATES
            .iter()
            .filter(|template| only.is_none_or(|id| id == template.id))
        {
            let made = self.write_document(folder_path, template)?;
            files += 2;
            documents += 1;
            links.extend(made.links.iter().map(|(table, record)| {
                vec![template.id.to_owned(), table.clone(), record.clone()]
            }));
            index.push(vec![
                template.id.to_owned(),
                template.phase.to_owned(),
                template.title.to_owned(),
                format!("{}.{}", template.file, template.extension()),
                template.pages().join(" "),
                made.records.to_string(),
                made.form.code.clone(),
                made.revision.clone(),
                made.status.clone(),
            ]);
            said.push(format!(
                "  {}/{}.{} ({} records)",
                template.phase,
                template.file,
                template.extension(),
                made.records
            ));
        }
        // The index of the set, made when the whole set is: which document reads which pages.
        if only.is_none() {
            for (file, lines) in [(INDEX_FILE, &index), (LINKS_FILE, &links)] {
                let mut text = String::from('\u{feff}');
                for line in lines {
                    let cells = line.iter().map(|cell| csv_cell(cell)).collect::<Vec<_>>();
                    text.push_str(&cells.join(","));
                    text.push('\n');
                }
                let path = folder_path.join(file);
                std::fs::write(&path, text)
                    .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
                said.push(format!("  {file}"));
                files += 1;
            }
        }
        self.write_made_for(folder_path)?;
        self.documents_folder = Some(folder.to_owned());
        Ok(format!(
            "made {documents} documents ({files} files, a PDF beside each document) in {folder}\n{}",
            said.join("\n")
        ))
    }

    /// The documents, each with its place in the phases and whether the file in the folder
    /// is the same as what the records say now; with one picked, what it will hold.
    pub fn page_project_documents(&mut self, select: Option<&str>) -> Result<Page, String> {
        let folder = self.documents_folder();
        let picked = select
            .and_then(|text| text.split(':').next())
            .and_then(|id| {
                TEMPLATES
                    .iter()
                    .chain(MEDICAL_DOCUMENTS.iter())
                    .find(|template| template.id == id)
            });
        // A submission of a part picked: the package for its supplier.
        let targets = self.package_targets()?;
        let package = select.and_then(|id| targets.iter().find(|target| target.submission == id));
        let mut rows = Vec::new();
        let (mut made_count, mut stale, mut records) = (0, 0, 0);
        for template in &TEMPLATES {
            let made = self.document_made_like_on_disk(template, &folder)?;
            let on_disk =
                std::fs::read(path_of(Path::new(&folder), template, template.extension()));
            let pdf_same = std::fs::read(path_of(Path::new(&folder), template, "pdf"))
                .is_ok_and(|bytes| bytes == made.pdf);
            let (status, tone) = match on_disk {
                Err(_) => ("not made", Tone::Blue),
                Ok(bytes) if bytes == made.text.as_bytes() && pdf_same => {
                    made_count += 1;
                    ("up to date", Tone::Green)
                }
                Ok(_) => {
                    made_count += 1;
                    stale += 1;
                    ("out of date", Tone::Orange)
                }
            };
            records += made.records;
            rows.push(TableRow {
                id: template.id.to_owned(),
                cells: vec![
                    Cell::Link(template.id.to_owned()),
                    Cell::text(template.phase),
                    Cell::text(template.title),
                    Cell::text(format!("{}.{}", template.file, template.extension())),
                    Cell::text(made.records.to_string()),
                    Cell::text(format!("{} rev {}", made.form.code, made.revision)),
                    Cell::Pill(status.to_owned(), tone),
                ],
            });
        }
        let mut tables = vec![Table {
            title: "Documents of the project".to_owned(),
            columns: [
                "Id", "Phase", "Document", "File", "Records", "Form", "State",
            ]
            .map(str::to_owned)
            .to_vec(),
            rows,
        }];
        tables.push(Table {
            title: "Medical device file (ISO 13485, ISO 14971)".to_owned(),
            columns: ["Id", "Document", "File", "Records", "Form", "State"]
                .map(str::to_owned)
                .to_vec(),
            rows: self.medical_rows()?,
        });
        let mut actions = vec![
            PageAction {
                label: "Make all documents".to_owned(),
                command: "make-documents".to_owned(),
            },
            PageAction {
                label: "Make medical device file".to_owned(),
                command: "make-medical-file".to_owned(),
            },
        ];
        let mut detail = None;
        // The official forms: each has a controlled document record that says its revision.
        let controls = self.document_controls()?;
        let forms = all_forms();
        let unregistered = forms
            .iter()
            .filter(|form| !controls.registered(form))
            .count();
        if unregistered > 0 {
            actions.push(PageAction {
                label: "Register forms".to_owned(),
                command: "register-forms".to_owned(),
            });
        }
        if !targets.is_empty() {
            tables.push(Table {
                title: "Packages for suppliers (a PPAP submission each)".to_owned(),
                columns: ["Id", "Part", "Supplier", "Customer", "Level", "Revision"]
                    .map(str::to_owned)
                    .to_vec(),
                rows: targets
                    .iter()
                    .map(|target| TableRow {
                        id: target.submission.clone(),
                        cells: vec![
                            Cell::Link(target.submission.clone()),
                            Cell::text(format!("{} {}", target.part_number, target.part_name)),
                            Cell::text(target.supplier.clone()),
                            Cell::text(target.customer.clone()),
                            Cell::text(target.level.clone()),
                            Cell::text(target.revision.clone()),
                        ],
                    })
                    .collect(),
            });
        }
        if let Some(target) = package {
            actions.push(PageAction {
                label: "Make PPAP documents".to_owned(),
                command: format!("make-ppap {}", target.submission),
            });
            actions.push(PageAction {
                label: "Make supplier package".to_owned(),
                command: format!("make-supplier-package {}", target.submission),
            });
            let scope = self.part_scope(target)?;
            detail = Some(DetailPanel {
                title: format!("Package for the supplier of {}", target.submission),
                fields: vec![
                    (
                        "Part".to_owned(),
                        Cell::text(format!("{} {}", target.part_number, target.part_name)),
                    ),
                    ("Supplier".to_owned(), Cell::text(target.supplier.clone())),
                    (
                        "Hands over".to_owned(),
                        Cell::text(
                            TEMPLATES
                                .iter()
                                .filter(|template| {
                                    super::supplier_package::HANDED_OVER.contains(&template.id)
                                })
                                .map(|template| template.title)
                                .collect::<Vec<_>>()
                                .join(", "),
                        ),
                    ),
                    (
                        "Asks back".to_owned(),
                        Cell::text(format!("the 18 PPAP elements at level {}", target.level)),
                    ),
                    ("Folder".to_owned(), Cell::text(self.package_folder(target))),
                    (
                        "Records".to_owned(),
                        Cell::text(super::ppap_package::scope_said(&scope)),
                    ),
                ],
            });
        }
        if let Some(template) = picked {
            let medical = template.id.starts_with("md_");
            if !medical {
                actions.push(PageAction {
                    label: "Make this document".to_owned(),
                    command: format!("make-documents {}", template.id),
                });
            }
            let base = if medical {
                self.medical_folder()
            } else {
                folder.clone()
            };
            let shown = path_of(Path::new(&base), template, template.extension());
            detail = Some(DetailPanel {
                title: template.title.to_owned(),
                fields: vec![
                    ("Purpose".to_owned(), Cell::text(template.purpose)),
                    ("File".to_owned(), Cell::text(shown.display().to_string())),
                    (
                        "Read from".to_owned(),
                        Cell::text(template.pages().join(", ")),
                    ),
                ]
                .into_iter()
                .chain(
                    controls
                        .block(&form_of(template))
                        .into_iter()
                        .map(|(name, value)| (name, Cell::text(value))),
                )
                .collect(),
            });
            // What the document holds: the tables themselves.
            for (page, _, mut table) in self.document_parts(template)? {
                table.title = format!(
                    "{} / {}",
                    template.title,
                    if table.title == page {
                        page
                    } else {
                        table.title
                    }
                );
                for (number, row) in table.rows.iter_mut().enumerate() {
                    row.id = format!("{}:{}", template.id, number + 1);
                }
                tables.push(table);
            }
        }
        Ok(Page {
            id: "projectdocs".to_owned(),
            title: "Project documents".to_owned(),
            description: format!(
                "The documents of the project, made from templates and the records, and saved in the folder {folder} (one subfolder per phase; text or register, each with a PDF)."
            ),
            actions,
            kpis: vec![
                Kpi {
                    label: "Documents".to_owned(),
                    value: TEMPLATES.len().to_string(),
                    foot: "templates".to_owned(),
                    tone: Tone::Blue,
                },
                Kpi {
                    label: "Made".to_owned(),
                    value: made_count.to_string(),
                    foot: "files in the folder".to_owned(),
                    tone: Tone::Green,
                },
                Kpi {
                    label: "Out of date".to_owned(),
                    value: stale.to_string(),
                    foot: "records changed since".to_owned(),
                    tone: if stale > 0 { Tone::Orange } else { Tone::Green },
                },
                Kpi {
                    label: "Records".to_owned(),
                    value: records.to_string(),
                    foot: "in all documents".to_owned(),
                    tone: Tone::Blue,
                },
                Kpi {
                    label: "Forms not registered".to_owned(),
                    value: unregistered.to_string(),
                    foot: format!("of {} official forms", forms.len()),
                    tone: if unregistered > 0 {
                        Tone::Orange
                    } else {
                        Tone::Green
                    },
                },
            ],
            charts: Vec::new(),
            tables,
            detail,
            findings: Vec::new(),
        })
    }
}
