//! Bringing documents onto the timeline: one file, or a folder with what is under it (the
//! folder a SharePoint library or a OneDrive is kept in on the disk, a project's directory).
//!
//! Each document becomes `add-record communication ... --kind=document`: when it was last
//! changed (as the document records it, else as the disk does), who wrote it, the records it
//! names and the start of its text. A document changed since it was last brought in carries
//! a new time and so becomes a new entry; an unchanged one is refused as already there. A
//! document that cannot be read is entered too, and says why.

use std::path::{Path, PathBuf};

use crate::documents::{extension_of, extract, EXTENSIONS};

const EXCERPT: usize = 240;

/// The most documents one import takes.
const MOST_FILES: usize = 1000;

/// The commands the documents of a file or a folder stand for, oldest first.
pub fn commands(path: &str) -> Result<Vec<Vec<String>>, String> {
    let location = Path::new(path);
    let files = if location.is_dir() {
        let files = documents_under(location)?;
        if files.is_empty() {
            return Err(format!(
                "{path} holds no document that can be read ({})",
                EXTENSIONS.join(", ")
            ));
        }
        files
    } else if location.is_file() {
        vec![location.to_path_buf()]
    } else {
        return Err(format!("cannot read {path}"));
    };
    let root = if location.is_dir() {
        Some(location)
    } else {
        location.parent()
    };
    let mut commands = files
        .iter()
        .map(|file| {
            let shown = root
                .and_then(|root| file.strip_prefix(root).ok())
                .unwrap_or(file)
                .display()
                .to_string()
                .replace('\\', "/");
            command_of(file, &shown)
        })
        .collect::<Vec<_>>();
    // The name of an entry begins with its day and time.
    commands.sort_by(|a, b| a.get(2).cmp(&b.get(2)));
    Ok(commands)
}

/// The documents of a folder and the folders in it; the files an office program keeps while
/// a document is open (`~$...`) and the hidden ones are left out.
fn documents_under(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut folders = vec![root.to_path_buf()];
    let mut files = Vec::new();
    while let Some(folder) = folders.pop() {
        let entries = std::fs::read_dir(&folder)
            .map_err(|error| format!("cannot read {}: {error}", folder.display()))?;
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || name.starts_with("~$") {
                continue;
            }
            // A link is not followed: it may lead back up.
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                folders.push(entry.path());
            } else if kind.is_file() {
                let extension = extension_of(&name);
                if EXTENSIONS.contains(&extension.as_str())
                    || matches!(extension.as_str(), "doc" | "xls" | "ppt")
                {
                    files.push(entry.path());
                }
            }
        }
        if files.len() > MOST_FILES {
            return Err(format!(
                "{} holds more than {MOST_FILES} documents: choose a smaller folder",
                root.display()
            ));
        }
    }
    files.sort();
    Ok(files)
}

fn changed_on_disk(file: &Path) -> (String, String) {
    let seconds = std::fs::metadata(file)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_secs() as i64);
    let (year, month, day) = crate::calendar::civil_from_days(seconds.div_euclid(86_400));
    let of_day = seconds.rem_euclid(86_400);
    (
        format!("{year:04}-{month:02}-{day:02}"),
        format!("{:02}:{:02}", of_day / 3600, of_day % 3600 / 60),
    )
}

fn command_of(file: &Path, shown: &str) -> Vec<String> {
    let (author, when, text) = match extract(&file.display().to_string()) {
        Ok(document) => {
            let mut words = document.text();
            if words.trim().is_empty() {
                words = document.warnings.join("; ");
            }
            if !document.title.is_empty() && !words.starts_with(&document.title) {
                words = format!("{}: {words}", document.title);
            }
            let when = (!document.date.is_empty()).then_some((document.date, document.time));
            (document.author, when, words)
        }
        Err(problem) => {
            let why = problem.rsplit(": ").next().unwrap_or_default();
            (String::new(), None, format!("(not read: {why})"))
        }
    };
    let (date, time) = when.unwrap_or_else(|| changed_on_disk(file));
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let about = crate::email_import::mentions(&format!("{shown} {words}"));
    let mut args = vec![
        "add-record".to_owned(),
        "communication".to_owned(),
        format!("{date} {time} document: {shown}"),
        "--kind=document".to_owned(),
        format!("--date={date}"),
        format!("--time={time}"),
    ];
    for (name, value) in [
        ("from", author),
        ("about", about.join(" ")),
        ("attachments", shown.to_owned()),
        ("excerpt", words.chars().take(EXCERPT).collect()),
    ] {
        if !value.is_empty() {
            args.push(format!("--{name}={value}"));
        }
    }
    args
}
