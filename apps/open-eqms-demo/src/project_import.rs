//! Bringing a project in from files: the Project Scope, the Project Statement, a list of
//! requirements and a list of orders. A file is turned into the same commands a person would
//! type; the session runs and journals each of them, so a replay needs no file.

use crate::project_model::{kind_name, parts_of, DOCUMENT_KINDS};

pub const IMPORT_KINDS: [&str; 10] = [
    "documents",
    "emails",
    "scope",
    "statement",
    "requirements",
    "orders",
    "customers",
    "meetings",
    "events",
    "tolerances",
];

/// One line of a CSV file as fields: `;` or `,` between, quotes around a field that holds the
/// separator.
pub fn split_csv(line: &str, separator: char) -> Vec<String> {
    let (mut fields, mut current, mut quoted) = (Vec::new(), String::new(), false);
    for character in line.chars() {
        match character {
            '"' => quoted = !quoted,
            c if c == separator && !quoted => {
                fields.push(std::mem::take(&mut current).trim().to_owned())
            }
            c => current.push(c),
        }
    }
    fields.push(current.trim().to_owned());
    fields
}

fn separator_of(header: &str) -> char {
    if header.matches(';').count() >= header.matches(',').count() && header.contains(';') {
        ';'
    } else {
        ','
    }
}

/// The text of a list item without its bullet or number: "- x", "* x", "12. x", "R-3: x" stay as
/// they are but the first three are cleaned.
fn item_text(line: &str) -> String {
    let line = line.trim();
    let line = line.trim_start_matches(['-', '*', '•']).trim_start();
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && line[digits..].starts_with(['.', ')']) {
        return line[digits + 1..].trim().to_owned();
    }
    line.to_owned()
}

fn column(header: &[String], names: &[&str]) -> Option<usize> {
    header.iter().position(|cell| {
        names
            .iter()
            .any(|name| cell.trim().eq_ignore_ascii_case(name))
    })
}

/// The commands a file stands for. An error names what is wrong with the file as a whole;
/// a line the command refuses is told when the commands run.
pub fn commands_of(kind: &str, path: &str) -> Result<Vec<Vec<String>>, String> {
    if !IMPORT_KINDS.contains(&kind) {
        return Err(format!(
            "the kind must be one of {}, got {kind}",
            IMPORT_KINDS.join(", ")
        ));
    }
    // Mail is read from a file or a folder of its own, and is not text to split into lines.
    if kind == "emails" {
        return crate::email_import::commands(path);
    }
    if kind == "documents" {
        return crate::document_import::commands(path);
    }
    let name = std::path::Path::new(path).file_stem().map_or_else(
        || kind.to_owned(),
        |stem| stem.to_string_lossy().into_owned(),
    );
    let extension = crate::documents::extension_of(path);
    // Plain text and CSV are read below; every other document the application knows gives
    // its tables and paragraphs.
    if crate::documents::EXTENSIONS.contains(&extension.as_str())
        && !matches!(extension.as_str(), "txt" | "md" | "csv" | "html" | "htm")
    {
        return from_document(kind, &name, path);
    }
    let bytes = std::fs::read(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    let text = crate::documents::plain_text(&bytes);
    if text.trim().is_empty() {
        return Err(format!("{path} is empty"));
    }
    commands_from(kind, &name, &text, extension == "csv")
}

/// The commands of an office or PDF document: a list is looked for in its tables, one after
/// the other; a text is taken as it reads.
fn from_document(kind: &str, name: &str, path: &str) -> Result<Vec<Vec<String>>, String> {
    let document = crate::documents::extract(path)?;
    let listed = matches!(
        kind,
        "customers" | "meetings" | "events" | "tolerances" | "orders" | "requirements"
    );
    if listed && !document.tables.is_empty() {
        let mut problem = None;
        for sheet in &document.tables {
            let text = crate::documents::csv_of(sheet);
            match commands_from(kind, name, &text, true) {
                Ok(commands) if !commands.is_empty() => return Ok(commands),
                Ok(_) => {}
                Err(error) => {
                    problem.get_or_insert(error);
                }
            }
        }
        // A requirement may also stand in the text beside a table of something else.
        if kind != "requirements" {
            return Err(problem.unwrap_or_else(|| format!("{path} holds no entry of this kind")));
        }
    }
    if listed && kind != "requirements" {
        return Err(format!("{path} holds no table"));
    }
    let text = document.paragraphs.join("\n");
    if text.trim().is_empty() {
        return Err(if document.warnings.is_empty() {
            format!("{path} holds no text")
        } else {
            format!("{path}: {}", document.warnings.join("; "))
        });
    }
    commands_from(kind, name, &text, false)
}

/// The commands of a text: `tabular` says it is a list with a header line and separators.
fn commands_from(
    kind: &str,
    name: &str,
    text: &str,
    tabular: bool,
) -> Result<Vec<Vec<String>>, String> {
    let command = |parts: &[&str]| {
        parts
            .iter()
            .map(|part| (*part).to_owned())
            .collect::<Vec<_>>()
    };
    if DOCUMENT_KINDS.contains(&kind) {
        let parts = parts_of(text);
        let many = parts.len() > 1;
        return Ok(parts
            .iter()
            .enumerate()
            .map(|(index, part)| {
                let title = if many {
                    format!("{name} (part {} of {})", index + 1, parts.len())
                } else {
                    name.to_owned()
                };
                command(&[
                    "add-project-document",
                    kind,
                    &title,
                    &format!("--body={part}"),
                ])
            })
            .collect());
    }
    if matches!(kind, "customers" | "meetings" | "events" | "tolerances") {
        return crate::workbook_import::commands_of(kind, text);
    }
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    if kind == "requirements" {
        if !tabular {
            return Ok(lines
                .map(|line| {
                    vec![
                        "add-requirement".to_owned(),
                        item_text(line),
                        format!("--source={name}"),
                    ]
                })
                .collect());
        }
        let first = lines.next().unwrap_or_default();
        let separator = separator_of(first);
        let header = split_csv(first, separator);
        let text_at = column(&header, &["text", "requirement", "requirements", "zahteva"])
            .ok_or("the first line of the CSV file must name a column text (or requirement)")?;
        let source_at = column(&header, &["source", "id", "vir"]);
        let priority_at = column(&header, &["priority", "prioriteta"]);
        return Ok(lines
            .map(|line| {
                let cells = split_csv(line, separator);
                let get = |index: Option<usize>| {
                    index
                        .and_then(|index| cells.get(index))
                        .cloned()
                        .unwrap_or_default()
                };
                let mut args = command(&["add-requirement", &get(Some(text_at))]);
                let source = get(source_at);
                args.push(format!(
                    "--source={}",
                    if source.is_empty() {
                        name.to_owned()
                    } else {
                        source
                    }
                ));
                let priority = get(priority_at).to_ascii_lowercase();
                if !priority.is_empty() {
                    args.push(format!("--priority={priority}"));
                }
                args
            })
            .collect());
    }
    // Orders: a CSV with a header.
    let first = lines.next().unwrap_or_default();
    let separator = separator_of(first);
    let header = split_csv(first, separator);
    let title_at = column(&header, &["title", "order", "name"])
        .ok_or("the first line of the CSV file must name a column title (or order)")?;
    let wanted = [
        ("product", column(&header, &["product"])),
        ("quantity", column(&header, &["quantity", "qty"])),
        ("due", column(&header, &["due", "date"])),
        ("customer", column(&header, &["customer"])),
        ("machine", column(&header, &["machine"])),
    ];
    Ok(lines
        .map(|line| {
            let cells = split_csv(line, separator);
            let mut args = command(&[
                "add-production-order",
                cells.get(title_at).map_or("", String::as_str),
            ]);
            for (option, index) in wanted {
                if let Some(value) = index
                    .and_then(|index| cells.get(index))
                    .filter(|v| !v.is_empty())
                {
                    args.push(format!("--{option}={value}"));
                }
            }
            args
        })
        .collect())
}

/// What a kind of import is called, for the report.
pub fn what(kind: &str) -> String {
    match kind {
        "requirements" => "requirements".to_owned(),
        "orders" => "orders".to_owned(),
        "customers" => "customers".to_owned(),
        "meetings" => "daily meeting items".to_owned(),
        "events" => "quality events".to_owned(),
        "emails" => "e-mail messages".to_owned(),
        "documents" => "documents".to_owned(),
        other => kind_name(other).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_lines_split_at_the_separator_outside_quotes() {
        assert_eq!(split_csv("a;b;c", ';'), ["a", "b", "c"]);
        assert_eq!(split_csv(r#"a,"b,c",d"#, ','), ["a", "b,c", "d"]);
        assert_eq!(split_csv("a;;c", ';'), ["a", "", "c"]);
    }

    #[test]
    fn a_bullet_or_a_number_is_not_part_of_a_requirement() {
        assert_eq!(
            item_text("- Part hardness >= 55 HRC"),
            "Part hardness >= 55 HRC"
        );
        assert_eq!(item_text("12. Cycle time <= 30 s"), "Cycle time <= 30 s");
        assert_eq!(item_text("R-3: keep it"), "R-3: keep it");
    }
}
