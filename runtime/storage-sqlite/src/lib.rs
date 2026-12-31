//! SQLite storage provider for Open-EQMS (SPEC-009, ADR-0006).
//!
//! One [`SqliteStore`] owns one connection to one database file. Its clones share that
//! connection, so engines that have to commit together are given clones of one store.
//! The provider keeps what the engines hand to it and gives it back unchanged; it holds no
//! business rules and no query language.
//!
//! A Unit of Work is collected in memory and written in one SQLite transaction at commit,
//! so nothing staged can be read before, and an independent write made while the unit is
//! open is not swept into it.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

mod events;
mod keep;
mod objects;
mod schema;
mod snapshot;
mod transactions;
mod values;

pub use crate::snapshot::Snapshot;

use open_eqms_object_runtime::types::{ObjectRecord, Version};
use open_eqms_runtime_contracts::UnitOfWork;
use open_eqms_transaction_engine::storage::PreparedTransaction;
use open_eqms_transaction_engine::types::TransactionId;
use rusqlite::Connection;
use std::fmt;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// The layout this build writes and reads.
pub const SCHEMA_VERSION: i64 = 1;

/// Why a database file could not be opened or read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StoreError {
    /// SQLite reported a failure.
    Sqlite(String),
    /// The file is a database of something else.
    NotOpenEqms,
    /// The file has a layout this build does not know.
    NewerLayout(i64),
    /// A snapshot can only be loaded into a database without records.
    NotEmpty,
}

impl fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(message) => write!(formatter, "sqlite: {message}"),
            Self::NotOpenEqms => formatter.write_str("the file is not an Open-EQMS database"),
            Self::NewerLayout(found) => write!(
                formatter,
                "the database has layout {found}; this program knows up to {SCHEMA_VERSION}"
            ),
            Self::NotEmpty => formatter.write_str("the database already holds records"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error.to_string())
    }
}

/// The work staged against the open Unit of Work.
#[derive(Clone)]
struct PendingUnit {
    unit_of_work: UnitOfWork,
    objects: Vec<(ObjectRecord, Version)>,
    transactions: Vec<PreparedTransaction>,
}

struct Inner {
    connection: Connection,
    pending: Option<PendingUnit>,
}

impl Inner {
    fn is_staged(&self, transaction_id: &TransactionId) -> bool {
        self.pending.as_ref().is_some_and(|pending| {
            pending
                .transactions
                .iter()
                .any(|prepared| prepared.id == *transaction_id)
        })
    }
}

/// A storage provider over one SQLite database. Clones share the connection.
#[derive(Clone)]
pub struct SqliteStore {
    inner: Arc<Mutex<Inner>>,
}

impl SqliteStore {
    /// Opens the database file, making it when it is not there. `created_at` is written
    /// into a new file and ignored for an existing one: the provider reads no clock.
    pub fn open(path: impl AsRef<Path>, created_at: &str) -> Result<Self, StoreError> {
        Self::prepare(Connection::open(path)?, created_at)
    }

    /// A database that lives only as long as the store, for tests.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        Self::prepare(Connection::open_in_memory()?, "")
    }

    fn prepare(mut connection: Connection, created_at: &str) -> Result<Self, StoreError> {
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.set_prepared_statement_cache_capacity(64);
        // Another program's database is refused before anything in it is changed.
        schema::check_and_create(&mut connection, created_at)?;
        // Write-ahead logging with a full sync: a commit that returned survives power loss.
        connection.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
        connection.execute_batch("PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON;")?;
        Ok(Self {
            inner: Arc::new(Mutex::new(Inner {
                connection,
                pending: None,
            })),
        })
    }

    /// The highest Event Append Sequence stored, so that a generator can go on after a
    /// restart. Zero when there is no Event.
    pub fn highest_event_append_sequence(&self) -> Result<u64, StoreError> {
        let inner = self.lock().map_err(StoreError::Sqlite)?;
        let highest: i64 = inner.connection.query_row(
            "SELECT COALESCE(MAX(append_sequence), 0) FROM events",
            [],
            |row| row.get(0),
        )?;
        u64::try_from(highest).map_err(|error| StoreError::Sqlite(error.to_string()))
    }

    fn lock(&self) -> Result<MutexGuard<'_, Inner>, String> {
        self.inner
            .lock()
            .map_err(|_| "sqlite store lock poisoned".to_owned())
    }
}

#[cfg(test)]
mod tests;
