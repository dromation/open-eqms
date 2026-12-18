//! The project as it is brought in: the Project Scope and the Project Statement (documents),
//! and the list of requirements, each of which is covered when a characteristic of a part or
//! a process answers it. Like `catalog_model`, the types are what a Content Package would
//! supply; nothing is built in. An AI (or a person) reads the state and the proposals of the AI
//! Pilot page and drives the project with the same commands as everyone else.

use crate::evidence_model::{choice, definition, prop, text};
use open_eqms_object_runtime::types::ObjectTypeDefinition;
use open_eqms_runtime_contracts::PropertyValueKind;

pub const DOCUMENT_TYPE: &str = "project.document";
pub const REQUIREMENT_TYPE: &str = "project.requirement";

pub const DOCUMENT_KINDS: [&str; 2] = ["scope", "statement"];
pub const PRIORITIES: [&str; 3] = ["must", "should", "could"];
pub const REQUIREMENT_STATUSES: [&str; 2] = ["open", "covered"];

/// The longest text of one document part; a longer file is stored in parts.
pub const PART_LENGTH: usize = 1800;

pub fn kind_name(kind: &str) -> &'static str {
    match kind {
        "scope" => "Project Scope",
        "statement" => "Project Statement",
        _ => "Document",
    }
}

pub fn project_object_type_definitions() -> Vec<ObjectTypeDefinition> {
    vec![
        definition(
            DOCUMENT_TYPE,
            vec![
                choice("kind", &DOCUMENT_KINDS),
                text("title", true),
                text("body", true),
            ],
        ),
        definition(
            REQUIREMENT_TYPE,
            vec![
                text("text", true),
                text("source", false),
                choice("priority", &PRIORITIES),
                choice("status", &REQUIREMENT_STATUSES),
                // The characteristic on a part or process that answers it.
                prop("covered_by", PropertyValueKind::Reference, false),
            ],
        ),
    ]
}

/// A text cut into parts of at most `PART_LENGTH` characters, at line ends where it can.
pub fn parts_of(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    for line in text.lines() {
        let mut line = line.to_owned();
        while line.chars().count() > PART_LENGTH {
            let cut = line
                .char_indices()
                .nth(PART_LENGTH)
                .map_or(line.len(), |(index, _)| index);
            if !current.is_empty() {
                parts.push(std::mem::take(&mut current));
            }
            parts.push(line[..cut].to_owned());
            line = line[cut..].to_owned();
        }
        if current.chars().count() + line.chars().count() + 1 > PART_LENGTH && !current.is_empty() {
            parts.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push('\n');
        }
        current.push_str(&line);
    }
    if !current.trim().is_empty() {
        parts.push(current);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_is_cut_into_parts_that_fit() {
        let long = (0..400)
            .map(|n| format!("line {n}"))
            .collect::<Vec<_>>()
            .join("\n");
        let parts = parts_of(&long);
        assert!(parts.len() > 1);
        assert!(parts.iter().all(|part| part.chars().count() <= PART_LENGTH));
        assert_eq!(parts.join("\n"), long);
        assert_eq!(parts_of("short"), vec!["short".to_owned()]);
        assert!(parts_of("  \n ").is_empty());
    }
}
