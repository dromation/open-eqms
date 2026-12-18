//! The register of the documents between departments.

use super::workspace::{form, text_arg, text_opt};
use super::*;
use crate::docs_model::{DEPARTMENT_DOCUMENT_TYPE, STARTER_DOCUMENTS};
use crate::view_model::ActionForm;

impl DemoApp {
    pub(in crate::scenario) fn add_department_document_inner(
        &mut self,
        title: &str,
        args: &[String],
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let options = options(args, &["from", "to", "when", "app", "note"])?;
        let from = options
            .get("from")
            .ok_or("--from (the department that makes it) is required")?;
        let to = options
            .get("to")
            .ok_or("--to (the departments that need it) is required")?;
        let known = rows(&self.query_quality(DEPARTMENT_DOCUMENT_TYPE, None, None)?)
            .iter()
            .any(|other| other.text("title").as_deref() == Some(title));
        if known {
            return Err(format!("the document {title} is in the register already"));
        }
        let mut properties = BTreeMap::from([
            ("title".to_owned(), text_value(title)),
            ("from".to_owned(), text_value(from)),
            ("to".to_owned(), text_value(to)),
        ]);
        for name in ["when", "app", "note"] {
            if let Some(value) = options.get(name) {
                properties.insert(name.to_owned(), text_value(value));
            }
        }
        let id = self.create_quality_object(
            DEPARTMENT_DOCUMENT_TYPE,
            properties,
            BTreeSet::new(),
            format!("department document {title}"),
        )?;
        Ok(format!(
            "created {DEPARTMENT_DOCUMENT_TYPE} {id}: {title}, from {from} to {to}"
        ))
    }

    /// Puts the usual documents of a plant in the register, those that are not in it yet.
    pub(in crate::scenario) fn load_department_documents_inner(
        &mut self,
    ) -> Result<String, String> {
        self.ensure_metadata_registered()?;
        let present = rows(&self.query_quality(DEPARTMENT_DOCUMENT_TYPE, None, None)?)
            .iter()
            .filter_map(|record| record.text("title"))
            .collect::<BTreeSet<_>>();
        let mut added = 0;
        for starter in &STARTER_DOCUMENTS {
            if present.contains(starter.title) {
                continue;
            }
            let mut properties = BTreeMap::from([
                ("title".to_owned(), text_value(starter.title)),
                ("from".to_owned(), text_value(starter.from)),
                ("to".to_owned(), text_value(starter.to)),
                ("when".to_owned(), text_value(starter.when)),
            ]);
            if !starter.app.is_empty() {
                properties.insert("app".to_owned(), text_value(starter.app));
            }
            self.create_quality_object(
                DEPARTMENT_DOCUMENT_TYPE,
                properties,
                BTreeSet::new(),
                format!("department document {}", starter.title),
            )?;
            added += 1;
        }
        Ok(format!(
            "loaded {added} usual documents of a plant ({} were in the register already)",
            STARTER_DOCUMENTS.len() - added
        ))
    }

    pub(super) fn department_document_forms(
        &mut self,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        Ok(Some(match button {
            "New document" => form(
                "New document between departments",
                "add-department-document",
                vec![
                    text_arg("Document"),
                    text_opt("Made by (department)", "from", true),
                    text_opt("Needed by (departments, comma separated)", "to", true),
                    text_opt("How often", "when", false),
                    text_opt("Made in the application by (page or command)", "app", false),
                    text_opt("Note", "note", false),
                ],
            ),
            "Load usual documents" => form(
                "Load the usual documents of a plant",
                "load-department-documents",
                Vec::new(),
            ),
            _ => return Ok(None),
        }))
    }
}
