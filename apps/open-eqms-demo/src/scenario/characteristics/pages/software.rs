//! The page `software`: the programs of this computer (CAD, a spreadsheet, a calculation, an
//! electronics program, anything else), each with a shortcut that starts it and places its
//! window beside this one, so that the documentation and the program are open together. The
//! programs are records of the register `software`; the programs found on the usual places of the
//! computer are listed below and taken in with one button (`software-use-found`).

use super::super::*;
use super::operations::{action, table};
use super::{field, rows};
use crate::programs::{find_installed, kind_of, subfolder, Found};
use crate::view_model::{Cell, Finding, Page, Tone};

pub(super) const TYPE: &str = "registry.software";

/// A program of the register.
#[derive(Clone, Debug)]
pub(crate) struct Program {
    pub id: String,
    pub name: String,
    /// One of `crate::programs::KINDS`.
    pub kind: &'static str,
    pub path: String,
    /// A file the program opens by default (optional).
    pub opens: String,
    /// Whether its window is placed beside the window of Open-EQMS when it starts.
    pub dock: bool,
}

impl DemoApp {
    /// The programs of the register, in the order they were entered.
    pub(crate) fn program_records(&self) -> Result<Vec<Program>, String> {
        let mut all = rows(&self.query_quality(TYPE, None, None)?);
        all.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        Ok(all
            .iter()
            .map(|row| Program {
                id: row.id.clone(),
                name: field(Some(row), "name"),
                kind: kind_of(&field(Some(row), "kind")),
                path: field(Some(row), "path"),
                opens: field(Some(row), "opens"),
                dock: !field(Some(row), "dock").trim().eq_ignore_ascii_case("no"),
            })
            .collect())
    }

    /// The programs found on this computer that no record names yet.
    pub(crate) fn program_found_new(&self) -> Result<Vec<Found>, String> {
        let known: Vec<String> = self
            .program_records()?
            .into_iter()
            .map(|program| program.path.to_lowercase())
            .collect();
        Ok(find_installed()
            .into_iter()
            .filter(|found| !known.contains(&found.path.to_lowercase()))
            .collect())
    }

    pub(super) fn page_software(&mut self, select: Option<&str>) -> Result<Page, String> {
        self.ensure_metadata_registered()?;
        let mut page = self.page_register("software", select)?;
        page.charts.clear();
        page.findings.clear();
        let programs = self.program_records()?;
        let found = find_installed();
        let new = self.program_found_new()?;
        for program in programs
            .iter()
            .filter(|program| std::path::Path::new(&program.path).exists())
        {
            page.actions.push(action(
                &format!("Open {}", program.name),
                &format!("software-open {}", program.id),
            ));
        }
        if !new.is_empty() {
            page.actions
                .push(action("Use the programs found", "software-use-found"));
        }
        page.tables.push(table(
            "Found on this computer",
            &["Program", "Kind", "File", "Kept"],
            found
                .iter()
                .map(|one| {
                    let kept = programs
                        .iter()
                        .any(|program| program.path.eq_ignore_ascii_case(&one.path));
                    crate::view_model::TableRow {
                        id: String::new(),
                        cells: vec![
                            Cell::text(&one.name),
                            Cell::text(&one.kind),
                            Cell::text(&one.path),
                            Cell::Pill(
                                if kept { "yes" } else { "not yet" }.to_owned(),
                                if kept { Tone::Green } else { Tone::Orange },
                            ),
                        ],
                    }
                })
                .collect(),
        ));
        // The files of each kind of program that is kept, in its subfolder of the project
        // folder: the newest are offered to open with the first program of that kind.
        let mut shown: Vec<&str> = Vec::new();
        for program in programs
            .iter()
            .filter(|program| std::path::Path::new(&program.path).exists())
        {
            if shown.contains(&program.kind) {
                continue;
            }
            shown.push(program.kind);
            let Some(folder) = self.program_folder(program.kind) else {
                continue;
            };
            let files = crate::programs::files_in(&folder, program.kind);
            let short_of = |file: &std::path::Path| {
                file.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default()
            };
            for file in files.iter().take(3) {
                let short = short_of(file);
                page.actions.push(action(
                    &format!("Open {short} with {}", program.name),
                    &format!("software-open {} \"{short}\"", program.id),
                ));
            }
            page.tables.push(table(
                &format!("Files in {}", folder.display()),
                &["File", "Kind"],
                files
                    .iter()
                    .take(30)
                    .map(|file| {
                        let short = short_of(file);
                        crate::view_model::TableRow {
                            id: String::new(),
                            cells: vec![
                                Cell::text(&short),
                                Cell::text(
                                    file.extension()
                                        .map(|ext| ext.to_string_lossy().to_uppercase())
                                        .unwrap_or_default(),
                                ),
                            ],
                        }
                    })
                    .collect(),
            ));
        }
        if self.project_folder().is_none() {
            page.findings.push(Finding {
                title: "No project folder is chosen yet: a program starts in its own folder".to_owned(),
                items: vec!["Press Project folder and choose where the project keeps its files; the files of each program then go to its own subfolder (CAD, Spreadsheets, Calculations, Electronics, Programs).".to_owned()],
            });
        }
        let missing: Vec<String> = programs
            .iter()
            .filter(|program| !std::path::Path::new(&program.path).exists())
            .map(|program| {
                format!(
                    "{} {}: no program at {}",
                    program.id, program.name, program.path
                )
            })
            .collect();
        if !missing.is_empty() {
            page.findings.push(Finding {
                title: "A program is not where its record says (the record may come from another computer)"
                    .to_owned(),
                items: missing,
            });
        }
        page.findings.push(Finding {
            title: "How it works".to_owned(),
            items: vec![
                "Press Use the programs found to take in the programs installed here, or New software for any other: choose its kind and the file that starts it.".to_owned(),
                format!(
                    "Press Open <program> to start it. On Windows its window is placed on the right of the screen and this window on the left (docking: {}); set Place beside this window to no in the record to leave the windows where they are. Open-EQMS does not wait for the program and does not read its files.",
                    if crate::docking::supported() { "on" } else { "not on this system" }
                ),
                "The program starts in the subfolder of its kind in the project folder (page Project folder), so what you save there lands in the project; the newest files have a button.".to_owned(),
                format!(
                    "A default file in the record is opened with the program; software-open <record> <file> opens any other file (a name alone is looked for in the subfolder, for example {}).",
                    subfolder("CAD")
                ),
            ],
        });
        Ok(page)
    }
}
