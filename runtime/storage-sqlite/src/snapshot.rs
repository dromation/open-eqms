//! Loading a whole state into an empty database at once: the way in for what was kept
//! before there was a database. The records are written as they are, with the numbers and
//! hashes they already have, in one SQLite transaction.

use crate::{events, objects, transactions, SqliteStore, StoreError};
use open_eqms_event_engine::types::{EventRecord, EventTypeDefinition};
use open_eqms_object_runtime::types::{ObjectRecord, ObjectTypeDefinition};
use open_eqms_transaction_engine::types::TransactionRecord;
use rusqlite::TransactionBehavior;

/// Everything the engines keep.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    /// The registered Object Types.
    pub object_types: Vec<ObjectTypeDefinition>,
    /// The Objects as they are now.
    pub objects: Vec<ObjectRecord>,
    /// The registered Event Types.
    pub event_types: Vec<EventTypeDefinition>,
    /// The Business Event Log.
    pub events: Vec<EventRecord>,
    /// The Transaction log, already numbered and hashed.
    pub transactions: Vec<TransactionRecord>,
}

impl SqliteStore {
    /// Writes a snapshot into a database that holds nothing: all of it or nothing. A
    /// database with records in it is refused, so that no fact can be written over.
    pub fn load(&self, snapshot: &Snapshot) -> Result<(), StoreError> {
        let mut inner = self.lock().map_err(StoreError::Sqlite)?;
        let transaction = inner
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        for table in [
            "object_types",
            "objects",
            "event_types",
            "events",
            "transactions",
        ] {
            let held: i64 =
                transaction.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                    row.get(0)
                })?;
            if held != 0 {
                return Err(StoreError::NotEmpty);
            }
        }
        for definition in &snapshot.object_types {
            objects::put_type(&transaction, definition)?;
        }
        for record in &snapshot.objects {
            objects::insert(&transaction, record)?;
        }
        for definition in &snapshot.event_types {
            events::put_type(&transaction, definition)?;
        }
        for record in &snapshot.events {
            events::insert(&transaction, record)?;
        }
        for record in &snapshot.transactions {
            transactions::insert(&transaction, record)?;
        }
        transaction.commit()?;
        Ok(())
    }
}
