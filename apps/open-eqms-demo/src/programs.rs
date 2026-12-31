//! Programs: the software a person already has (CAD, a spreadsheet, a calculation or an
//! electronics program, anything else), found on this computer or entered by hand, and started
//! from Open-EQMS with a shortcut, so that the documentation and the program are open side by
//! side (`docking`). Nothing of a program is built in or linked: Open-EQMS only starts it (with
//! a file when one is named), does not read its files and does not wait for it.
//!
//! The programs are records of the register `software` (`registers_menu`); this file knows where
//! the usual ones are installed, what kind they are and how to start one.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The kinds of program; the kind says which subfolder of the project folder the files of the
/// program are kept in. An empty kind is CAD (the first programs were CAD only).
pub const KINDS: [&str; 5] = ["CAD", "Spreadsheet", "Calculation", "Electronics", "Other"];

/// The kind as it is spelled in `KINDS`; an empty one is CAD and an unknown one is Other.
pub fn kind_of(text: &str) -> &'static str {
    let text = text.trim();
    if text.is_empty() {
        return KINDS[0];
    }
    KINDS
        .iter()
        .find(|kind| kind.eq_ignore_ascii_case(text))
        .copied()
        .unwrap_or("Other")
}

/// The subfolder of the project folder that the files of a kind of program are kept in.
pub fn subfolder(kind: &str) -> &'static str {
    match kind_of(kind) {
        "CAD" => "CAD",
        "Spreadsheet" => "Spreadsheets",
        "Calculation" => "Calculations",
        "Electronics" => "Electronics",
        _ => "Programs",
    }
}

/// A program that is looked for on the usual places of the computer.
pub struct Known {
    pub name: &'static str,
    /// One of `KINDS`.
    pub kind: &'static str,
    /// Below a program folder of Windows (`Program Files`, ...); a part ending in `*` stands for
    /// any folder that begins so (a version), the newest first.
    pub windows: &'static [&'static str],
    /// Below a folder of programs of Linux or macOS.
    pub unix: &'static [&'static str],
}

pub const KNOWN: [Known; 16] = [
    Known {
        name: "FreeCAD",
        kind: "CAD",
        windows: &["FreeCAD*/bin/FreeCAD.exe"],
        unix: &["freecad", "FreeCAD", "FreeCAD.app"],
    },
    Known {
        name: "SOLIDWORKS",
        kind: "CAD",
        windows: &["SOLIDWORKS Corp/SOLIDWORKS/SLDWORKS.exe"],
        unix: &[],
    },
    Known {
        name: "Autodesk Inventor",
        kind: "CAD",
        windows: &["Autodesk/Inventor */Bin/Inventor.exe"],
        unix: &[],
    },
    Known {
        name: "AutoCAD",
        kind: "CAD",
        windows: &["Autodesk/AutoCAD */acad.exe"],
        unix: &["AutoCAD.app"],
    },
    Known {
        name: "Autodesk Fusion",
        kind: "CAD",
        windows: &["Autodesk/webdeploy/production/*/Fusion360.exe"],
        unix: &["Autodesk Fusion.app"],
    },
    Known {
        name: "Solid Edge",
        kind: "CAD",
        windows: &["Siemens/Solid Edge */Program/Edge.exe"],
        unix: &[],
    },
    Known {
        name: "Siemens NX",
        kind: "CAD",
        windows: &["Siemens/NX*/NXBIN/ugraf.exe"],
        unix: &[],
    },
    Known {
        name: "PTC Creo",
        kind: "CAD",
        windows: &["PTC/Creo */Parametric/bin/parametric.exe"],
        unix: &[],
    },
    Known {
        name: "CATIA",
        kind: "CAD",
        windows: &["Dassault Systemes/B*/win_b64/code/bin/CATSTART.exe"],
        unix: &[],
    },
    Known {
        name: "DraftSight",
        kind: "CAD",
        windows: &["Dassault Systemes/DraftSight/bin/DraftSight.exe"],
        unix: &["DraftSight.app"],
    },
    Known {
        name: "BricsCAD",
        kind: "CAD",
        windows: &["Bricsys/BricsCAD*/bricscad.exe"],
        unix: &["BricsCAD.app"],
    },
    Known {
        name: "LibreCAD",
        kind: "CAD",
        windows: &["LibreCAD/LibreCAD.exe"],
        unix: &["librecad", "LibreCAD.app"],
    },
    Known {
        name: "LibreOffice Calc",
        kind: "Spreadsheet",
        windows: &["LibreOffice/program/scalc.exe"],
        unix: &["localc", "LibreOffice.app"],
    },
    Known {
        name: "Microsoft Excel",
        kind: "Spreadsheet",
        windows: &["Microsoft Office/root/Office*/EXCEL.EXE"],
        unix: &["Microsoft Excel.app"],
    },
    Known {
        name: "GNU Octave",
        kind: "Calculation",
        windows: &["GNU Octave/Octave-*/mingw64/bin/octave-gui.exe"],
        unix: &["octave", "Octave.app"],
    },
    Known {
        name: "KiCad",
        kind: "Electronics",
        windows: &["KiCad/*/bin/kicad.exe"],
        unix: &["kicad", "KiCad.app"],
    },
];

/// A program that was found, with the file that starts it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub name: String,
    pub kind: String,
    pub path: String,
}

/// The folders a program is looked for in on this computer.
fn roots() -> Vec<PathBuf> {
    if cfg!(windows) {
        ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"]
            .iter()
            .filter_map(std::env::var_os)
            .map(PathBuf::from)
            .chain(
                std::env::var_os("LOCALAPPDATA")
                    .map(PathBuf::from)
                    .into_iter()
                    .flat_map(|local| [local.join("Programs"), local]),
            )
            .collect()
    } else {
        let mut all: Vec<PathBuf> = [
            "/usr/bin",
            "/usr/local/bin",
            "/snap/bin",
            "/opt",
            "/Applications",
        ]
        .iter()
        .map(PathBuf::from)
        .collect();
        if let Some(path) = std::env::var_os("PATH") {
            all.extend(std::env::split_paths(&path));
        }
        all
    }
}

/// What a pattern stands for below a folder: the newest version first.
fn expand(base: &Path, parts: &[&str]) -> Vec<PathBuf> {
    let Some((first, rest)) = parts.split_first() else {
        return if base.exists() {
            vec![base.to_path_buf()]
        } else {
            Vec::new()
        };
    };
    let Some(prefix) = first.strip_suffix('*') else {
        return expand(&base.join(first), rest);
    };
    let Ok(listing) = std::fs::read_dir(base) else {
        return Vec::new();
    };
    let prefix = prefix.to_lowercase();
    let mut names: Vec<String> = listing
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.to_lowercase().starts_with(&prefix))
        .collect();
    names.sort_by(|a, b| b.cmp(a));
    names
        .iter()
        .flat_map(|name| expand(&base.join(name), rest))
        .collect()
}

/// The programs of the list that are below these folders.
pub fn find_in(roots: &[PathBuf], windows: bool) -> Vec<Found> {
    let mut found: Vec<Found> = Vec::new();
    for known in &KNOWN {
        let patterns = if windows { known.windows } else { known.unix };
        let path = roots.iter().find_map(|root| {
            patterns.iter().find_map(|pattern| {
                let parts: Vec<&str> = pattern.split('/').collect();
                expand(root, &parts).into_iter().find(|path| {
                    // A program, not a folder of the same name (a .app is a folder).
                    path.is_file() || path.extension().is_some_and(|ext| ext == "app")
                })
            })
        });
        if let Some(path) = path {
            found.push(Found {
                name: known.name.to_owned(),
                kind: known.kind.to_owned(),
                path: path.display().to_string(),
            });
        }
    }
    found
}

/// The programs of the list that are installed on this computer.
pub fn find_installed() -> Vec<Found> {
    find_in(&roots(), cfg!(windows))
}

/// What is run to start a program: the program and its arguments. A `.app` of macOS is
/// started with `open -a`.
pub fn command_for(path: &str, file: Option<&str>) -> (String, Vec<String>) {
    if path.to_lowercase().ends_with(".app") {
        let mut args = vec!["-a".to_owned(), path.to_owned()];
        args.extend(file.map(str::to_owned));
        return ("open".to_owned(), args);
    }
    (
        path.to_owned(),
        file.map(str::to_owned).into_iter().collect(),
    )
}

/// The extensions of the files of a kind of program; empty for any file.
fn extensions(kind: &str) -> &'static [&'static str] {
    const SHEETS: [&str; 6] = ["ods", "xlsx", "xlsm", "xls", "csv", "ots"];
    const CALCULATIONS: [&str; 4] = ["m", "mat", "oct", "ipynb"];
    const ELECTRONICS: [&str; 6] = ["kicad_pro", "kicad_sch", "kicad_pcb", "sch", "brd", "gbr"];
    match kind_of(kind) {
        "CAD" => &CAD,
        "Spreadsheet" => &SHEETS,
        "Calculation" => &CALCULATIONS,
        "Electronics" => &ELECTRONICS,
        _ => &[],
    }
}

const CAD: [&str; 24] = [
    "fcstd",
    "step",
    "stp",
    "iges",
    "igs",
    "stl",
    "dwg",
    "dxf",
    "dwf",
    "sldprt",
    "sldasm",
    "slddrw",
    "ipt",
    "iam",
    "idw",
    "ipn",
    "prt",
    "asm",
    "drw",
    "catpart",
    "catproduct",
    "catdrawing",
    "par",
    "psm",
];

/// The files of a kind of program in a folder (drawings, spreadsheets, ...), the newest first.
pub fn files_in(folder: &Path, kind: &str) -> Vec<PathBuf> {
    let wanted = extensions(kind);
    let Ok(listing) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = listing
        .flatten()
        .filter(|entry| entry.path().is_file())
        .filter(|entry| {
            entry
                .path()
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| {
                    wanted.is_empty() || wanted.contains(&ext.to_lowercase().as_str())
                })
        })
        .map(|entry| {
            let time = entry
                .metadata()
                .and_then(|data| data.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            (time, entry.path())
        })
        .collect();
    files.sort_by(|a, b| b.cmp(a));
    files.into_iter().map(|(_, path)| path).collect()
}

/// Starts the program, with a file when one is named, and does not wait for it. With a folder
/// (the subfolder of its kind in the project folder) the program starts there, so that what it
/// saves lands in the project; the folder is made when it is not there. With `dock` its window
/// and the window of Open-EQMS are placed side by side once the program shows its window (on
/// Windows; see `docking`).
pub fn launch(
    name: &str,
    path: &str,
    file: Option<&str>,
    folder: Option<&Path>,
    dock: bool,
) -> Result<String, String> {
    if path.trim().is_empty() {
        return Err(format!(
            "{name} has no program file; open its record and enter it, or press Use the programs found"
        ));
    }
    if !Path::new(path).exists() {
        return Err(format!(
            "{name} is not at {path} on this computer; correct the path in its record or press Use the programs found"
        ));
    }
    if let Some(file) = file {
        if !Path::new(file).is_file() {
            return Err(format!("the file {file} does not exist"));
        }
    }
    let (program, args) = command_for(path, file);
    let mut command = Command::new(&program);
    if let Some(folder) = folder {
        std::fs::create_dir_all(folder)
            .map_err(|error| format!("cannot make the folder {}: {error}", folder.display()))?;
        command.current_dir(folder);
    }
    let windows_before = (dock && crate::docking::supported()).then(crate::docking::before);
    command
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("cannot start {name} ({path}): {error}"))?;
    let docked = windows_before.is_some();
    if let Some(before) = windows_before {
        crate::docking::dock_when_shown(before);
    }
    let at = folder.map_or(String::new(), |folder| format!(" in {}", folder.display()));
    let beside = if docked {
        "; its window is placed beside this one when it appears"
    } else {
        ""
    };
    Ok(match file {
        Some(file) => format!("started {name} with {file}{at}{beside}"),
        None => format!("started {name}{at}{beside}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("open-eqms-cad-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn touch(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"x").unwrap();
    }

    #[test]
    fn installed_programs_are_found_and_the_newest_version_wins() {
        let root = folder("find");
        touch(&root.join("FreeCAD 0.21/bin/FreeCAD.exe"));
        touch(&root.join("FreeCAD 1.0/bin/FreeCAD.exe"));
        touch(&root.join("Autodesk/Inventor 2024/Bin/Inventor.exe"));
        touch(&root.join("Autodesk/Inventor 2025/Bin/Inventor.exe"));
        touch(&root.join("LibreCAD/LibreCAD.exe"));
        let found = find_in(std::slice::from_ref(&root), true);
        let names: Vec<&str> = found.iter().map(|one| one.name.as_str()).collect();
        assert_eq!(names, ["FreeCAD", "Autodesk Inventor", "LibreCAD"]);
        assert!(found[0].path.contains("FreeCAD 1.0"), "{:?}", found[0]);
        assert!(found[1].path.contains("Inventor 2025"), "{:?}", found[1]);
        // Nothing of the list is below an empty folder.
        assert!(find_in(&[folder("empty")], true).is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn the_kind_of_a_program_says_where_its_files_are_kept() {
        assert_eq!(kind_of(""), "CAD");
        assert_eq!(kind_of("spreadsheet"), "Spreadsheet");
        assert_eq!(kind_of("something else"), "Other");
        assert_eq!(subfolder(""), "CAD");
        assert_eq!(subfolder("Spreadsheet"), "Spreadsheets");
        assert_eq!(subfolder("Other"), "Programs");
        let root = folder("kinds");
        touch(&root.join("LibreOffice/program/scalc.exe"));
        touch(&root.join("KiCad/9.0/bin/kicad.exe"));
        let found = find_in(std::slice::from_ref(&root), true);
        let kinds: Vec<(&str, &str)> = found
            .iter()
            .map(|one| (one.name.as_str(), one.kind.as_str()))
            .collect();
        assert_eq!(
            kinds,
            [
                ("LibreOffice Calc", "Spreadsheet"),
                ("KiCad", "Electronics")
            ]
        );
        let files = folder("files");
        touch(&files.join("plan.ods"));
        touch(&files.join("part.step"));
        assert_eq!(files_in(&files, "Spreadsheet").len(), 1);
        assert_eq!(files_in(&files, "CAD").len(), 1);
        assert_eq!(files_in(&files, "Other").len(), 2);
        let _ = std::fs::remove_dir_all(root);
        let _ = std::fs::remove_dir_all(files);
    }

    #[test]
    fn programs_of_linux_are_found_by_their_file_name() {
        let root = folder("unix");
        touch(&root.join("freecad"));
        let found = find_in(std::slice::from_ref(&root), false);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "FreeCAD");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_program_is_started_with_its_file_and_an_app_of_macos_with_open() {
        assert_eq!(
            command_for("C:/cad/cad.exe", Some("part.step")),
            ("C:/cad/cad.exe".to_owned(), vec!["part.step".to_owned()])
        );
        assert_eq!(command_for("C:/cad/cad.exe", None).1, Vec::<String>::new());
        assert_eq!(
            command_for("/Applications/FreeCAD.app", Some("a.FCStd")),
            (
                "open".to_owned(),
                vec![
                    "-a".to_owned(),
                    "/Applications/FreeCAD.app".to_owned(),
                    "a.FCStd".to_owned()
                ]
            )
        );
    }

    #[test]
    fn a_program_that_is_not_there_or_a_missing_file_is_refused_in_words() {
        let none = launch("Some CAD", "", None, None, false).unwrap_err();
        assert!(none.contains("has no program file"), "{none}");
        let gone = launch("Some CAD", "/no/such/cad.exe", None, None, false).unwrap_err();
        assert!(gone.contains("is not at /no/such/cad.exe"), "{gone}");
        let here = std::env::current_exe().unwrap().display().to_string();
        let file =
            launch("Some CAD", &here, Some("/no/such/drawing.dwg"), None, false).unwrap_err();
        assert!(file.contains("does not exist"), "{file}");
    }
}
