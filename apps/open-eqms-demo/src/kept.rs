//! ADR-0015: the database beside the journal keeps the Business Events and Transactions as
//! they happened. The journal rebuilds the state; where it now computes something else than
//! what was kept, the kept record stands and the person is told. Nothing kept is written
//! over or removed: a database of another journal is set aside under a new name.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use open_eqms_storage_sqlite::{Snapshot, SqliteStore};

use crate::clock::machine_time;
use crate::journal::Journal;
use crate::scenario::DemoApp;

/// Where the records of a journal are kept: beside it, `<name>.db`.
pub fn path_of(journal: &Path) -> PathBuf {
    let beside = journal.with_extension("db");
    if beside == journal {
        journal.with_extension("kept.db")
    } else {
        beside
    }
}

/// Run when the records are opened. Returns what the person should be told.
pub fn open(app: &mut DemoApp, journal: &Journal) -> Vec<String> {
    let marks = (0, 0);
    settle(app, journal, marks, true).unwrap_or_else(|problem| vec![problem])
}

/// Run after commands that changed something; `before` is what there was before them.
pub fn keep(app: &mut DemoApp, journal: &Journal, before: (u64, u64)) -> Vec<String> {
    settle(app, journal, before, false).unwrap_or_else(|problem| vec![problem])
}

/// The kept records go with a copy of a journal.
pub fn copy(from: &Path, to: &Path) -> Result<(), String> {
    let (source, target) = (path_of(from), path_of(to));
    if !source.is_file() || source == target {
        return Ok(());
    }
    if target.exists() {
        set_aside(&target)?;
    }
    let store = SqliteStore::open(&source, "").map_err(|error| error.to_string())?;
    store
        .copy_to(&target.to_string_lossy())
        .map_err(|error| error.to_string())
}

fn settle(
    app: &mut DemoApp,
    journal: &Journal,
    before: (u64, u64),
    opening: bool,
) -> Result<Vec<String>, String> {
    let path = path_of(journal.path());
    let mut told = Vec::new();
    let Some(owner) = journal.first_entry() else {
        if opening && path.is_file() {
            let name = set_aside(&path)?;
            told.push(format!(
                "the journal is empty, but there was a database of records beside it: set aside as {name}"
            ));
        }
        return Ok(told);
    };
    let fail = |error: &dyn std::fmt::Display| {
        format!("cannot keep records in {}: {error}", path.display())
    };
    let open_store = || SqliteStore::open(&path, &machine_time()).map_err(|error| fail(&error));
    let existed = path.is_file();
    let mut store = open_store()?;
    let mut held = store.journal().map_err(|error| fail(&error))?;
    let written = store
        .highest_event_append_sequence()
        .map_err(|error| fail(&error))?;
    if held.as_ref().is_some_and(|held| *held != owner) || (held.is_none() && written > 0) {
        drop(store);
        let name = set_aside(&path)?;
        told.push(format!(
            "the database beside the journal belonged to other records: set aside as {name}"
        ));
        store = open_store()?;
        held = None;
    }
    let new = held.is_none();
    let after = if new {
        (0, 0)
    } else {
        // What an earlier writing missed is taken up with what is new.
        let transactions = store.highest_append_index().map_err(|error| fail(&error))?;
        let events = store
            .highest_event_append_sequence()
            .map_err(|error| fail(&error))?;
        (before.0.min(events), before.1.min(transactions))
    };
    let computed = app.facts_after(after)?;
    let kept = crate::storage::kept_after(&store, after).map_err(|error| fail(&error))?;

    let mut add = Snapshot::default();
    let mut stand = Snapshot::default();
    let mut without = (0, 0);

    let mut events: BTreeMap<_, _> = kept
        .events
        .into_iter()
        .map(|record| (record.append_sequence, record))
        .collect();
    for record in computed.events {
        match events.remove(&record.append_sequence) {
            None => add.events.push(record),
            Some(held) if held.id != record.id => without.0 += 1,
            // By their written form, so that a value that is not a number equals itself.
            Some(held) if format!("{held:?}") != format!("{record:?}") => stand.events.push(held),
            Some(_) => {}
        }
    }
    without.0 += events.len();

    let mut transactions: BTreeMap<_, _> = kept
        .transactions
        .into_iter()
        .map(|record| (record.append_index, record))
        .collect();
    for record in computed.transactions {
        match transactions.remove(&record.append_index) {
            None => add.transactions.push(record),
            Some(held) if held.id != record.id => without.1 += 1,
            Some(held) if format!("{held:?}") != format!("{record:?}") => {
                stand.transactions.push(held);
            }
            Some(_) => {}
        }
    }
    without.1 += transactions.len();

    if !add.events.is_empty() || !add.transactions.is_empty() || (new && !existed) {
        store
            .add_facts(
                &owner,
                &computed.event_types,
                &add.events,
                &add.transactions,
            )
            .map_err(|error| fail(&error))?;
    }
    if opening && new && !add.events.is_empty() {
        told.push(format!(
            "{} was not there: made from the journal with {} events and {} transactions",
            path.display(),
            add.events.len(),
            add.transactions.len()
        ));
    }
    if !stand.events.is_empty() || !stand.transactions.is_empty() {
        told.push(format!(
            "{} events and {} transactions come out differently from what was kept; the kept ones stand",
            stand.events.len(),
            stand.transactions.len()
        ));
        app.take_kept(stand);
    }
    if without != (0, 0) {
        told.push(format!(
            "{} holds {} events and {} transactions that the journal does not give; they stay there",
            path.display(),
            without.0,
            without.1
        ));
    }
    Ok(told)
}

/// Renames the database, and what SQLite keeps beside it, to a name that is free.
fn set_aside(path: &Path) -> Result<String, String> {
    let free = (1..10_000)
        .map(|number| path.with_extension(format!("set-aside-{number}.db")))
        .find(|candidate| !candidate.exists())
        .ok_or_else(|| "too many databases set aside".to_owned())?;
    for suffix in ["", "-wal", "-shm"] {
        let beside = |of: &Path| {
            let mut name = of.as_os_str().to_owned();
            name.push(suffix);
            PathBuf::from(name)
        };
        if beside(path).exists() {
            std::fs::rename(beside(path), beside(&free))
                .map_err(|error| format!("cannot set aside {}: {error}", path.display()))?;
        }
    }
    Ok(free.display().to_string())
}
