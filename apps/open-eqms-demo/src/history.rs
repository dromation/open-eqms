//! History library: an append-only record of Object states, so that any past state
//! can be recalled and two points in time can be compared.
//!
//! Every entry is a full snapshot of one Object at one version, with the command that
//! caused it and the Transaction that audited it. Positions are 1, 2, 3, ... in the
//! order entries were recorded; a point in time is "after entry N". Nothing is ever
//! changed or removed, so a past state is the same every time it is asked for.
//!
//! This is demo-level. SPEC-001 places historical revisions in the Transaction/Audit
//! Log, whose records today carry only a summary of the old and new value. See the
//! work log and SPEC-008 for what moving this into the Runtime would take.

use open_eqms_object_runtime::types::ObjectRecord;
use open_eqms_runtime_contracts::{ObjectId, PropertyValue, Version};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq)]
pub struct HistoryEntry {
    pub position: u64,
    /// The command that caused this state.
    pub cause: String,
    /// The Transaction that audited the change, when one is known.
    pub transaction: Option<String>,
    pub record: ObjectRecord,
}

#[derive(Clone, Debug, Default)]
pub struct History {
    entries: Vec<HistoryEntry>,
    /// Newest recorded version per Object, kept beside the entries so that the question
    /// "has this Object changed since its last snapshot" costs a lookup, not a scan.
    latest: BTreeMap<ObjectId, Version>,
    /// The newest position of the history this one was taken from, when some of its entries
    /// were withheld: positions stay what they were.
    through: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyDiff {
    pub name: String,
    pub before: Option<PropertyValue>,
    pub after: Option<PropertyValue>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChangeKind {
    Created,
    Changed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ObjectChange {
    pub id: ObjectId,
    pub object_type: String,
    pub kind: ChangeKind,
    pub version_before: Option<Version>,
    pub version_after: Version,
    pub lifecycle: Option<(String, String)>,
    pub properties: Vec<PropertyDiff>,
    pub relations_added: Vec<String>,
    pub relations_removed: Vec<String>,
}

impl History {
    pub fn new() -> Self {
        Self::default()
    }

    /// Position of the newest entry; 0 when nothing has been recorded.
    pub fn last_position(&self) -> u64 {
        self.through
            .max(self.entries.last().map_or(0, |entry| entry.position))
    }

    /// Adds what was recorded in a history taken from this one with `without`, so that
    /// nothing written meanwhile is lost when the whole one is put back.
    pub fn take_in(&mut self, newer: Self) {
        let last = self.last_position();
        for entry in newer.entries {
            if entry.position > last {
                self.latest
                    .insert(entry.record.id.clone(), entry.record.version);
                self.entries.push(entry);
            }
        }
    }

    /// The history without these Objects, as it is shown to someone who may not be sent
    /// them. Every entry keeps its position.
    pub fn without(&self, hidden: &BTreeSet<ObjectId>) -> Self {
        Self {
            entries: self
                .entries
                .iter()
                .filter(|entry| !hidden.contains(&entry.record.id))
                .cloned()
                .collect(),
            latest: self
                .latest
                .iter()
                .filter(|(id, _)| !hidden.contains(*id))
                .map(|(id, version)| (id.clone(), *version))
                .collect(),
            through: self.last_position(),
        }
    }

    pub fn entries(&self) -> &[HistoryEntry] {
        &self.entries
    }

    pub fn latest_version(&self, id: &ObjectId) -> Option<Version> {
        self.latest.get(id).copied()
    }

    /// Appends a snapshot and returns its position. A snapshot must be newer than the
    /// last one recorded for the same Object, so history can never run backwards.
    pub fn record(
        &mut self,
        cause: &str,
        transaction: Option<String>,
        record: ObjectRecord,
    ) -> Result<u64, String> {
        if let Some(latest) = self.latest_version(&record.id) {
            if record.version <= latest {
                return Err(format!(
                    "{} version {} is not newer than the recorded version {}",
                    record.id,
                    record.version.value(),
                    latest.value()
                ));
            }
        }
        let position = self.last_position() + 1;
        self.latest.insert(record.id.clone(), record.version);
        self.entries.push(HistoryEntry {
            position,
            cause: cause.to_owned(),
            transaction,
            record,
        });
        Ok(position)
    }

    pub fn entries_of(&self, id: &ObjectId) -> Vec<&HistoryEntry> {
        self.entries
            .iter()
            .filter(|entry| &entry.record.id == id)
            .collect()
    }

    pub fn position_of_transaction(&self, transaction: &str) -> Option<u64> {
        self.entries
            .iter()
            .find(|entry| entry.transaction.as_deref() == Some(transaction))
            .map(|entry| entry.position)
    }

    /// The newest snapshot of every Object recorded at or before `position`, by id.
    pub fn state_at(&self, position: u64) -> Vec<ObjectRecord> {
        let mut latest = BTreeMap::<&ObjectId, &ObjectRecord>::new();
        for entry in self
            .entries
            .iter()
            .take_while(|entry| entry.position <= position)
        {
            latest.insert(&entry.record.id, &entry.record);
        }
        latest.into_values().cloned().collect()
    }

    pub fn object_at(&self, id: &ObjectId, position: u64) -> Option<&ObjectRecord> {
        self.entries
            .iter()
            .take_while(|entry| entry.position <= position)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .find(|entry| &entry.record.id == id)
            .map(|entry| &entry.record)
    }

    /// What changed between two points in time, per Object, in id order.
    pub fn changes_between(&self, from: u64, to: u64) -> Result<Vec<ObjectChange>, String> {
        if from > to {
            return Err(format!("cannot compare backwards: {from} is after {to}"));
        }
        let before = self
            .state_at(from)
            .into_iter()
            .map(|record| (record.id.clone(), record))
            .collect::<BTreeMap<_, _>>();
        let mut changes = Vec::new();
        for after in self.state_at(to) {
            let previous = before.get(&after.id);
            if previous == Some(&after) {
                continue;
            }
            changes.push(diff(previous, &after));
        }
        Ok(changes)
    }
}

fn diff(before: Option<&ObjectRecord>, after: &ObjectRecord) -> ObjectChange {
    let names = before
        .map(|record| record.properties.keys())
        .into_iter()
        .flatten()
        .chain(after.properties.keys())
        .collect::<BTreeSet<_>>();
    let properties = names
        .into_iter()
        .filter_map(|name| {
            let old = before.and_then(|record| record.properties.get(name));
            let new = after.properties.get(name);
            (old != new).then(|| PropertyDiff {
                name: name.clone(),
                before: old.cloned(),
                after: new.cloned(),
            })
        })
        .collect();

    let describe = |record: &ObjectRecord| {
        record
            .relations
            .iter()
            .map(|relation| format!("{} -> {}", relation.relation_type, relation.target_id))
            .collect::<BTreeSet<_>>()
    };
    let old_relations = before.map(describe).unwrap_or_default();
    let new_relations = describe(after);

    let lifecycle = before
        .map(|record| record.lifecycle_state.as_str())
        .filter(|state| *state != after.lifecycle_state.as_str())
        .map(|state| (state.to_owned(), after.lifecycle_state.as_str().to_owned()));

    ObjectChange {
        id: after.id.clone(),
        object_type: after.object_type.name.clone(),
        kind: if before.is_some() {
            ChangeKind::Changed
        } else {
            ChangeKind::Created
        },
        version_before: before.map(|record| record.version),
        version_after: after.version,
        lifecycle,
        properties,
        relations_added: new_relations.difference(&old_relations).cloned().collect(),
        relations_removed: old_relations.difference(&new_relations).cloned().collect(),
    }
}
