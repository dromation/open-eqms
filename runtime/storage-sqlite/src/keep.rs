//! Keeping facts as they happen (ADR-0015): Events and Transactions are added as they are,
//! with the numbers and hashes they already have, and never written again.

use crate::{events, transactions, SqliteStore, StoreError};
use open_eqms_event_engine::types::{EventRecord, EventTypeDefinition};
use open_eqms_transaction_engine::types::TransactionRecord;
use rusqlite::{params, OptionalExtension, TransactionBehavior};

impl SqliteStore {
    /// Which journal the database belongs to; nothing for one no journal has written to.
    pub fn journal(&self) -> Result<Option<String>, StoreError> {
        let inner = self.lock().map_err(StoreError::Sqlite)?;
        Ok(inner
            .connection
            .query_row("SELECT value FROM meta WHERE name = 'journal'", [], |row| {
                row.get(0)
            })
            .optional()?)
    }

    /// Adds records that are not there, all of them or none. A number or identity that is
    /// taken refuses the whole call: a kept fact is not written over.
    pub fn add_facts(
        &self,
        journal: &str,
        event_types: &[EventTypeDefinition],
        new_events: &[EventRecord],
        new_transactions: &[TransactionRecord],
    ) -> Result<(), StoreError> {
        let mut inner = self.lock().map_err(StoreError::Sqlite)?;
        let transaction = inner
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        transaction.execute(
            "INSERT OR IGNORE INTO meta VALUES ('journal', ?1)",
            params![journal],
        )?;
        for definition in event_types {
            let there: Option<i64> = transaction
                .query_row(
                    "SELECT 1 FROM event_types WHERE name = ?1 AND version = ?2",
                    params![definition.type_ref.name, definition.type_ref.version],
                    |row| row.get(0),
                )
                .optional()?;
            if there.is_none() {
                events::put_type(&transaction, definition)?;
            }
        }
        for record in new_events {
            events::insert(&transaction, record)?;
        }
        for record in new_transactions {
            transactions::insert(&transaction, record)?;
        }
        transaction.commit()?;
        Ok(())
    }

    /// Writes a whole copy of the database into a new file.
    pub fn copy_to(&self, path: &str) -> Result<(), StoreError> {
        let inner = self.lock().map_err(StoreError::Sqlite)?;
        inner.connection.execute("VACUUM INTO ?1", params![path])?;
        Ok(())
    }
}
