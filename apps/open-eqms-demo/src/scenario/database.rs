//! `export-database`: the state the journal built, written once into a SQLite database
//! (SPEC-009). The program goes on working from the journal; the file is a copy.

use super::DemoApp;
use open_eqms_storage_sqlite::Snapshot;

impl DemoApp {
    /// The day taken as today: the one set, or the machine's (UTC).
    pub fn today(&self) -> String {
        self.today
            .clone()
            .unwrap_or_else(|| crate::clock::machine_time()[..10].to_owned())
    }

    pub fn set_today(&mut self, day: &str) {
        self.today = Some(day.to_owned());
    }

    /// When the command about to run was done; `None` leaves the demo clock in charge.
    pub fn record_time(&mut self, time: Option<String>) {
        self.clock.record_time(time);
    }

    /// The numbers of the newest Business Event and Transaction.
    pub fn fact_marks(&self) -> (u64, u64) {
        (
            self.event_store.last_sequence(),
            self.object_transaction_store.last_append_index(),
        )
    }

    pub fn facts_after(&self, marks: (u64, u64)) -> Result<Snapshot, String> {
        crate::storage::facts_after(&self.object_transaction_store, &self.event_store, marks)
    }

    /// The kept records stand in place of those computed again.
    pub fn take_kept(&mut self, facts: Snapshot) {
        for record in facts.events {
            self.event_store.take_kept(record);
        }
        for record in facts.transactions {
            self.object_transaction_store.take_kept(record);
        }
    }

    /// Writes the current state into a new database file and says what went in.
    pub fn export_database(&self, path: &str) -> Result<String, String> {
        let (objects, events, transactions) = crate::storage::write_database(
            &self.object_transaction_store,
            &self.event_store,
            path,
        )?;
        Ok(format!(
            "wrote {path}: {objects} objects, {events} events and {transactions} transactions, read back and equal (SQLite; a copy, the program goes on from its journal; it holds every record, whatever its classification)"
        ))
    }
}
