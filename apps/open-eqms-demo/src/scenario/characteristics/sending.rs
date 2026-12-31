//! Something is made to be sent out (ADR-0016): a report, a set of documents, the container,
//! the one HTML file. Who it is for is named, Security decides record by record what that
//! recipient may be sent, and while it is made the program does not have the other records:
//! no page, query, history or figure can bring one in.

use std::collections::{BTreeMap, BTreeSet};

use open_eqms_runtime_contracts::{
    AuthorizationEffect, AuthorizationProvider, AuthorizationRequest, AuthorizationTarget,
    CallerPermissionContext, PermissionAction,
};
use open_eqms_security::{
    ClassificationLevel, ClassificationLookup, ClassifiedSecurity, Clearance, EXPORT_ACTION,
};

use super::workspace::{field, fixed, form};
use super::*;
use crate::authorization::demo_export_security_engine;
use crate::view_model::{ActionForm, FieldArg, FieldKind, FormArg};

/// What a connected AI reads leaves the program too: it gets what this recipient gets.
pub(crate) const AI_CLEARANCE: &str = "inside";
/// The properties that say what a record is called.
const CALLED: [&str; 7] = [
    "name",
    "title",
    "part_number",
    "text",
    "label",
    "cause",
    "mode",
];

/// A record an AI is not shown: its identity and everything it has been called.
pub(crate) struct Hidden {
    pub id: String,
    pub called: Vec<String>,
}

/// The record that says how a record is classified; the latest one of a record holds.
pub(crate) const MARK_TYPE: &str = "registry.classification";
/// Where the files for a narrower recipient go when no folder is named.
const FOLDER_FOR: &str = "for_";
const NOTE_FILE: &str = "Made_For.txt";

/// Who is being written for, while it is written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Sent {
    /// The name of the clearance.
    pub to: &'static str,
    /// How many records are left out because of their classification.
    pub left_out: usize,
    /// The folder files go to when none is named.
    pub(crate) folder: String,
}

impl Sent {
    /// What the thing says of itself.
    pub fn note(&self) -> String {
        if self.to == "owner" {
            "Made for: owner (every classification).".to_owned()
        } else {
            format!(
                "Made for: {}. Records left out by their classification: {}.",
                self.to, self.left_out
            )
        }
    }
}

/// The recipients something can be made for, the widest first (ADR-0016), each with what it
/// is given in words.
pub(crate) const RECIPIENTS: [(&str, &str); 4] = [
    ("owner", "owner: everything"),
    (
        "inside",
        "inside: no trade secrets, restricted IP, personal data",
    ),
    ("partner", "partner: public, external, under NDA"),
    ("outside", "outside: public and external"),
];

/// The field of a form that asks who the thing is for.
pub(super) fn recipient_field(default: &str) -> FormArg {
    let choices = RECIPIENTS
        .map(|(value, said)| (value.to_owned(), said.to_owned()))
        .to_vec();
    field(
        "Who it is for",
        FieldArg::Option("for"),
        FieldKind::Choice(choices),
        default,
        true,
    )
}

/// The form that only asks who the thing is for, for a command that needs nothing else.
/// `words` are what follows the verb.
pub fn recipient_form(label: &str, verb: &str, words: &[&str], default: &str) -> ActionForm {
    let mut args = words.iter().map(|word| fixed(word)).collect::<Vec<_>>();
    args.push(recipient_field(default));
    form(label, verb, args)
}

struct Levels(BTreeMap<String, ClassificationLevel>);

impl ClassificationLookup for Levels {
    fn level_of(&self, target: &AuthorizationTarget) -> ClassificationLevel {
        self.0
            .get(target.object_identifier())
            .copied()
            .unwrap_or(ClassificationLevel::NotClassified)
    }
}

impl DemoApp {
    /// Who the thing being made is for, if something is being made to be sent.
    pub fn sent(&self) -> Option<&Sent> {
        self.sent.as_ref()
    }

    /// The forms of the buttons that make documents and packages.
    pub(super) fn sending_form(
        &mut self,
        select: Option<&str>,
        button: &str,
    ) -> Result<Option<ActionForm>, String> {
        let picked = select.and_then(|text| text.split(':').next());
        Ok(Some(match button {
            "Make all documents" => recipient_form(button, "make-documents", &[], "owner"),
            "Make this document" => {
                let id = picked.ok_or_else(|| "Pick the document first".to_owned())?;
                recipient_form(button, "make-documents", &[id], "owner")
            }
            "Make medical device file" => recipient_form(button, "make-medical-file", &[], "owner"),
            "Make PPAP documents" | "Make supplier package" => {
                let id = picked.ok_or_else(|| "Pick the submission first".to_owned())?;
                let target = self.package_target(id)?;
                let (verb, default) = if button == "Make PPAP documents" {
                    ("make-ppap", "owner")
                } else {
                    ("make-supplier-package", "partner")
                };
                recipient_form(button, verb, &[target.submission.as_str()], default)
            }
            _ => return Ok(None),
        }))
    }

    /// Beside the files of a folder: who they were made for and how much is not in them.
    pub(super) fn write_made_for(&self, folder: &std::path::Path) -> Result<(), String> {
        let Some(sent) = &self.sent else {
            return Ok(());
        };
        let path = folder.join(NOTE_FILE);
        std::fs::write(&path, format!("{}\n", sent.note()))
            .map_err(|error| format!("cannot write {}: {error}", path.display()))
    }

    /// The level of every record that has one: the latest classification of it, else what
    /// its own field `classification` says (documents and data assets have one).
    fn classification_levels(&self) -> Result<BTreeMap<String, ClassificationLevel>, String> {
        let types = self
            .quality_objects
            .values()
            .map(|object| object.type_name.clone())
            .collect::<BTreeSet<_>>();
        let level = |word: &str| match word {
            "personal" => Some(ClassificationLevel::PersonalData),
            other => ClassificationLevel::from_token(other)
                .filter(|level| *level != ClassificationLevel::NotClassified),
        };
        let mut levels = BTreeMap::new();
        let mut marks = Vec::new();
        for type_name in &types {
            let found = rows(&self.query_quality(type_name, None, None)?);
            if type_name == MARK_TYPE {
                marks = found;
                continue;
            }
            for row in found {
                if let Some(level) = row.text("classification").and_then(|word| level(&word)) {
                    levels.insert(row.id.clone(), level);
                }
            }
        }
        marks.sort_by(|a, b| crate::ids::in_order(&a.id, &b.id));
        for mark in marks {
            let target = mark.text("name").unwrap_or_default();
            match mark.text("level").and_then(|word| level(&word)) {
                Some(level) => levels.insert(target, level),
                // Marked "not classified" again.
                None => levels.remove(&target),
            };
        }
        Ok(levels)
    }

    /// The records this recipient may not be sent, as Security decides each. A
    /// classification goes where its record goes.
    fn withheld_from(
        &self,
        clearance: &Clearance,
    ) -> Result<(BTreeSet<ObjectId>, BTreeMap<String, ClassificationLevel>), String> {
        let levels = Levels(self.classification_levels()?);
        let engine = demo_export_security_engine(
            QUALITY_SOURCE,
            self.quality_objects
                .iter()
                .map(|(id, object)| (object.type_name.clone(), id.as_str().to_owned())),
        )?;
        let security = ClassifiedSecurity::new(&engine, &levels, clearance);
        let mut withheld = BTreeSet::new();
        for (id, object) in &self.quality_objects {
            if object.type_name == MARK_TYPE {
                continue;
            }
            let decision = security
                .decide(&AuthorizationRequest::new(
                    CallerPermissionContext::new(crate::authorization::DEMO_CALLER_CONTEXT),
                    PermissionAction::new(EXPORT_ACTION),
                    AuthorizationTarget::new(QUALITY_SOURCE, object.type_name.clone(), id.as_str()),
                ))
                .map_err(|error| error.to_string())?;
            if decision.effect() != AuthorizationEffect::Allow {
                withheld.insert(id.clone());
            }
        }
        let shown = self
            .quality_objects
            .iter()
            .filter(|(id, object)| object.type_name != MARK_TYPE && !withheld.contains(*id))
            .map(|(id, _)| id.as_str().to_owned())
            .collect::<BTreeSet<_>>();
        let of_nothing_shown = rows(&self.query_quality(MARK_TYPE, None, None)?)
            .into_iter()
            .filter(|mark| !shown.contains(&mark.text("name").unwrap_or_default()))
            .map(|mark| ObjectId::new(mark.id))
            .collect::<Vec<_>>();
        withheld.extend(of_nothing_shown);
        Ok((withheld, levels.0))
    }

    /// The records an AI is not shown; none when nothing is classified so.
    pub(crate) fn hidden_from_ai(&mut self) -> Result<Vec<Hidden>, String> {
        self.ensure_metadata_registered()?;
        let clearance = Clearance::named(AI_CLEARANCE).ok_or("no clearance for an AI")?;
        let (withheld, _) = self.withheld_from(&clearance)?;
        let mut found = Vec::new();
        for id in withheld {
            if self
                .quality_objects
                .get(&id)
                .is_some_and(|object| object.type_name == MARK_TYPE)
            {
                continue;
            }
            let mut called = BTreeSet::new();
            for entry in self.history.entries_of(&id) {
                for name in CALLED {
                    if let Some(PropertyValue::Text { value, .. }) =
                        entry.record.properties.get(name)
                    {
                        // Anything shorter would be found in ordinary words.
                        if value.trim().len() >= 3 {
                            called.insert(value.trim().to_owned());
                        }
                    }
                }
            }
            found.push(Hidden {
                id: id.as_str().to_owned(),
                called: called.into_iter().collect(),
            });
        }
        Ok(found)
    }

    /// Runs `make`, which only reads, over what an AI may be sent. With nothing classified
    /// out of its reach it runs as things are.
    pub fn for_ai<T>(
        &mut self,
        make: impl FnOnce(&mut Self) -> Result<T, String>,
    ) -> Result<T, String> {
        if self.hidden_from_ai()?.is_empty() {
            make(self)
        } else {
            self.sending_to(AI_CLEARANCE, make)
        }
    }

    /// Runs `make` for the recipient named `to`: see the module. `make` only reads.
    pub fn sending_to<T>(
        &mut self,
        to: &str,
        make: impl FnOnce(&mut Self) -> Result<T, String>,
    ) -> Result<T, String> {
        let clearance = Clearance::named(to).ok_or_else(|| {
            format!(
                "nothing is made for \"{to}\"; it is made for: {}",
                Clearance::NAMES.join(", ")
            )
        })?;
        if self.sent.is_some() {
            return Err("something is already being made to be sent".to_owned());
        }
        self.ensure_metadata_registered()?;
        let base = self.documents_folder();
        let folder = if clearance.name() == "owner" {
            base
        } else {
            format!("{base}/{FOLDER_FOR}{}", clearance.name())
        };
        // Everything may be sent to the owner: nothing to decide.
        let (withheld, levels) = if clearance.name() == "owner" {
            Default::default()
        } else {
            self.withheld_from(&clearance)?
        };
        let marks_withheld = withheld
            .iter()
            .filter(|id| {
                self.quality_objects
                    .get(*id)
                    .is_some_and(|object| object.type_name == MARK_TYPE)
            })
            .count();
        let mut left_out = withheld.len() - marks_withheld;
        // Assets cannot be classified, so they count as what nobody has classified.
        let assets_withheld = !clearance.allows(ClassificationLevel::NotClassified);
        let assets = assets_withheld.then(|| {
            left_out += self.registration_transactions_by_asset.len();
            (
                std::mem::take(&mut self.registration_transactions_by_asset),
                std::mem::take(&mut self.appended_events),
                std::mem::take(&mut self.appended_transactions),
            )
        });
        let mut records = BTreeMap::new();
        for id in &withheld {
            if let Some(object) = self.quality_objects.remove(id) {
                records.insert(id.clone(), object);
            }
        }
        // A transaction says what it changed: those of a withheld record go with it.
        let transactions = self
            .history
            .entries()
            .iter()
            .filter(|entry| withheld.contains(&entry.record.id))
            .filter_map(|entry| entry.transaction.clone())
            .filter(|transaction| self.appended_transactions.remove(transaction))
            .collect::<Vec<_>>();
        let history = (!withheld.is_empty()).then(|| {
            let shown = self.history.without(&withheld);
            std::mem::replace(&mut self.history, shown)
        });
        let documents_folder = self.documents_folder.clone();
        self.forget_what_was_read();
        let sent = Sent {
            to: clearance.name(),
            left_out,
            folder,
        };
        let note = sent.note();
        self.sent = Some(sent);

        let made = crate::pdf::noted(&note, || make(self));

        self.sent = None;
        self.quality_objects.extend(records);
        if let Some(mut whole) = history {
            whole.take_in(std::mem::take(&mut self.history));
            self.history = whole;
        }
        if let Some((assets, events, transactions)) = assets {
            self.registration_transactions_by_asset.extend(assets);
            self.appended_events.extend(events);
            self.appended_transactions.extend(transactions);
        }
        self.appended_transactions.extend(transactions);
        // Where the owner's documents are is not moved by what was made for another.
        if clearance.name() != "owner" {
            self.documents_folder = documents_folder;
        }
        self.forget_what_was_read();

        // A refusal that names a record that was left out says why it is not there.
        made.map_err(|error| {
            let named = error
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                .map(ObjectId::new)
                .find(|id| withheld.contains(id));
            match named {
                Some(id) => format!(
                    "{error}\n{} is classified {}: it is not made for {}",
                    id.as_str(),
                    levels
                        .get(id.as_str())
                        .copied()
                        .unwrap_or(ClassificationLevel::NotClassified)
                        .token()
                        .replace('_', " "),
                    clearance.name()
                ),
                None => error,
            }
        })
    }

    fn forget_what_was_read(&mut self) {
        *self.quality_policy_cache.borrow_mut() = None;
        if let Some(reads) = self.reads.borrow_mut().as_mut() {
            reads.clear();
        }
    }
}
