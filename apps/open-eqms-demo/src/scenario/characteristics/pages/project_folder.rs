//! The page `projectfolder`: where the project keeps all its files. The folder is chosen once,
//! with the form of the register `project-folder` (a button *Choose...* in the window, the path
//! typed in the browser); every document, PPAP file, report and file of a program is then
//! saved in it. The newest record is the folder in use.

use super::super::*;
use super::operations::{action, table};
use super::rows;
use crate::view_model::{Cell, Finding, Kpi, Page, Tone};

const TYPE: &str = "registry.project_folder";

/// The folders below the project folder that the programs make.
const SUBFOLDERS: [(&str, &str); 9] = [
    (
        "project-documents",
        "the project documents, one subfolder for each phase",
    ),
    (
        "PPAP_<submission>",
        "the files of a PPAP submission and its binder",
    ),
    (
        "Medical device file",
        "the documents of the file of a medical device",
    ),
    (
        "Supplier package",
        "what a supplier who submits by PPAP is given",
    ),
    ("CAD", "the drawings and models of the CAD programs"),
    ("Spreadsheets", "the files of the spreadsheet programs"),
    ("Calculations", "the files of the calculation programs"),
    ("Electronics", "the files of the electronics programs"),
    ("Programs", "the files of any other program"),
];

impl DemoApp {
    pub(super) fn page_project_folder(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut page = self.page_register("projectfolder", select)?;
        page.charts.clear();
        page.findings.clear();
        let folder = self.project_folder();
        let all = rows(&self.query_quality(TYPE, None, None)?);
        page.kpis = vec![Kpi {
            label: "Project folder".to_owned(),
            value: folder.clone().unwrap_or_else(|| "not chosen".to_owned()),
            foot: if folder.is_some() {
                format!("{} chosen so far", all.len())
            } else {
                "press New project folder".to_owned()
            },
            tone: if folder.is_some() {
                Tone::Green
            } else {
                Tone::Orange
            },
        }];
        if let Some(folder) = &folder {
            let exists = std::path::Path::new(folder).is_dir();
            page.tables.push(table(
                "What is saved in it",
                &["Folder", "What", "There"],
                SUBFOLDERS
                    .iter()
                    .map(|(name, what)| {
                        let there =
                            !name.contains('<') && std::path::Path::new(folder).join(name).is_dir();
                        crate::view_model::TableRow {
                            id: (*name).to_owned(),
                            cells: vec![
                                Cell::text(*name),
                                Cell::text(*what),
                                Cell::Pill(
                                    if there { "yes" } else { "not yet" }.to_owned(),
                                    if there { Tone::Green } else { Tone::Orange },
                                ),
                            ],
                        }
                    })
                    .collect(),
            ));
            if !exists {
                page.findings.push(Finding {
                    title: "The folder is not on this computer yet; it is made when the first file is saved".to_owned(),
                    items: vec![folder.clone()],
                });
            }
        }
        page.actions.push(action("Software", "page software"));
        page.findings.push(Finding {
            title: "How it works".to_owned(),
            items: vec![
                "Press New project folder and choose the folder of the project (in the browser type its full path). Do it once, at the start.".to_owned(),
                "Everything that is made as a file goes into it: make-documents, make-ppap, make-supplier-package, make-medical-file, and the files of the programs in a subfolder for each kind (CAD, Spreadsheets, Calculations, Electronics, Programs). --folder=<folder> in a command still names another folder for that one command.".to_owned(),
                "A new record changes the folder in use; the older ones stay as the history of where the project was kept.".to_owned(),
            ],
        });
        Ok(page)
    }
}
