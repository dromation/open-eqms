//! The project as it is brought in (demo content, `project_model`): documents (the Project Scope
//! and the Project Statement), requirements, and the covering of a requirement by a
//! characteristic.

use super::workspace::{field, fixed, form, text_arg, text_opt};
use super::*;
use crate::project_model::{
    kind_name, DOCUMENT_KINDS, DOCUMENT_TYPE, PRIORITIES, REQUIREMENT_TYPE,
};
use crate::quality_model::ASSIGNMENT_TYPE;
use crate::view_model::{ActionForm, FieldArg, FieldKind};

impl DemoApp {
    /// The form of the buttons of the project pages, or `None` for a button that is not theirs.
    pub fn project_form(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        match button {
            "New requirement" => {
                let priorities = PRIORITIES
                    .iter()
                    .map(|priority| ((*priority).to_owned(), (*priority).to_owned()))
                    .collect();
                Ok(Some(form(
                    "New requirement",
                    "add-requirement",
                    vec![
                        text_arg("The requirement"),
                        field(
                            "Priority",
                            FieldArg::Option("priority"),
                            FieldKind::Choice(priorities),
                            "should",
                            true,
                        ),
                        text_opt("Where it comes from", "source", false),
                    ],
                )))
            }
            "New document" => {
                let kinds = DOCUMENT_KINDS
                    .iter()
                    .map(|kind| ((*kind).to_owned(), kind_name(kind).to_owned()))
                    .collect();
                Ok(Some(form(
                    "New project document",
                    "add-project-document",
                    vec![
                        field(
                            "Kind",
                            FieldArg::Positional,
                            FieldKind::Choice(kinds),
                            "scope",
                            true,
                        ),
                        text_arg("Title"),
                        text_opt("Text", "body", true),
                    ],
                )))
            }
            "Cover requirement" => {
                let all = rows(&self.query_quality(REQUIREMENT_TYPE, None, None)?);
                let id = select
                    .filter(|id| all.iter().any(|row| row.id == *id))
                    .ok_or("Pick the requirement to cover first")?
                    .to_owned();
                let view = self.load_quality_view()?;
                let assignments = view
                    .assignments
                    .iter()
                    .filter(|assignment| assignment.text("ended_at").is_none())
                    .map(|assignment| {
                        (
                            assignment.id.clone(),
                            format!(
                                "{} {}",
                                assignment.id,
                                view.assignment_label(&assignment.id)
                            ),
                        )
                    })
                    .collect::<Vec<_>>();
                if assignments.is_empty() {
                    return Err("There is no characteristic on a part or process yet: \
                                add an item first"
                        .to_owned());
                }
                Ok(Some(form(
                    &format!("Cover {id}"),
                    "cover-requirement",
                    vec![
                        fixed(&id),
                        field(
                            "Answered by",
                            FieldArg::Positional,
                            FieldKind::Choice(assignments),
                            "",
                            true,
                        ),
                    ],
                )))
            }
            _ => Ok(None),
        }
    }

    pub(in crate::scenario) fn add_project_document_inner(
        &mut self,
        kind: &str,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        if !DOCUMENT_KINDS.contains(&kind) {
            return Err(format!(
                "the kind must be one of {}, got {kind}",
                DOCUMENT_KINDS.join(", ")
            ));
        }
        let title = title.trim();
        if title.is_empty() {
            return Err("the title must not be empty".to_owned());
        }
        let options = options(args, &["body"])?;
        let body = options
            .get("body")
            .map(|body| body.trim())
            .filter(|body| !body.is_empty())
            .ok_or("--body is required")?;
        if body.chars().count() > crate::project_model::PART_LENGTH + 200 {
            return Err(format!(
                "--body is longer than {} characters: import the file instead, it is stored in parts",
                crate::project_model::PART_LENGTH
            ));
        }
        if self
            .named(DOCUMENT_TYPE, "title", title)?
            .iter()
            .any(|document| document.text("kind").as_deref() == Some(kind))
        {
            return Err(format!("{title} is already a {}", kind_name(kind)));
        }
        let id = self.create_quality_object(
            DOCUMENT_TYPE,
            BTreeMap::from([
                ("kind".to_owned(), PropertyValue::EnumValue(kind.to_owned())),
                ("title".to_owned(), text_value(title)),
                ("body".to_owned(), text_value(body)),
            ]),
            BTreeSet::new(),
            format!("{} {title}", kind_name(kind)),
        )?;
        Ok(format!(
            "created {DOCUMENT_TYPE} {id}: {title} ({})",
            kind_name(kind)
        ))
    }

    pub(in crate::scenario) fn add_requirement_inner(
        &mut self,
        requirement: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let requirement = requirement.trim();
        if requirement.is_empty() {
            return Err("the requirement must not be empty".to_owned());
        }
        let options = options(args, &["priority", "source"])?;
        let priority = options.get("priority").map_or("should", String::as_str);
        if !PRIORITIES.contains(&priority) {
            return Err(format!(
                "--priority must be one of {}, got {priority}",
                PRIORITIES.join(", ")
            ));
        }
        if let Some(same) = self.named(REQUIREMENT_TYPE, "text", requirement)?.first() {
            return Err(format!("{requirement} is already requirement {}", same.id));
        }
        let mut properties = BTreeMap::from([
            ("text".to_owned(), text_value(requirement)),
            (
                "priority".to_owned(),
                PropertyValue::EnumValue(priority.to_owned()),
            ),
            (
                "status".to_owned(),
                PropertyValue::EnumValue("open".to_owned()),
            ),
        ]);
        if let Some(source) = options
            .get("source")
            .filter(|source| !source.trim().is_empty())
        {
            properties.insert("source".to_owned(), text_value(source.trim()));
        }
        let id = self.create_quality_object(
            REQUIREMENT_TYPE,
            properties,
            BTreeSet::new(),
            format!("requirement {requirement}"),
        )?;
        Ok(format!(
            "created {REQUIREMENT_TYPE} {id}: {requirement} ({priority})"
        ))
    }

    /// Says that a characteristic on a part or process answers the requirement.
    pub(in crate::scenario) fn cover_requirement_inner(
        &mut self,
        requirement_id: &str,
        assignment_id: &str,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let requirement = self
            .fetch_quality(REQUIREMENT_TYPE, requirement_id)
            .map_err(|_| format!("{requirement_id} is not a requirement"))?;
        let assignment = self
            .fetch_quality(ASSIGNMENT_TYPE, assignment_id)
            .map_err(|_| format!("{assignment_id} is not an assignment"))?;
        if let Some(ended) = assignment.text("ended_at") {
            return Err(format!(
                "{assignment_id} ended at {ended}; use an active assignment"
            ));
        }
        if requirement.text("covered_by").as_deref() == Some(assignment_id) {
            return Err(format!(
                "{requirement_id} is already covered by {assignment_id}"
            ));
        }
        let mut changes = ObjectChanges::default();
        changes.property_changes.insert(
            "covered_by".to_owned(),
            PropertyChange::Set(reference_value(assignment_id)),
        );
        changes.property_changes.insert(
            "status".to_owned(),
            PropertyChange::Set(PropertyValue::EnumValue("covered".to_owned())),
        );
        self.update_quality_object(
            &ObjectId::new(requirement_id),
            changes,
            "project.requirement.cover",
            format!(
                "covered_by={}",
                requirement.text("covered_by").unwrap_or_default()
            ),
            format!("covered_by={assignment_id}"),
        )?;
        Ok(format!("{requirement_id} is covered by {assignment_id}"))
    }
}
