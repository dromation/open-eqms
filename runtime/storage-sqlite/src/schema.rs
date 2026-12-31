//! The tables, their triggers and the layout version.

use crate::{StoreError, SCHEMA_VERSION};
use rusqlite::{params, Connection, TransactionBehavior};

/// "OEQM": how a database says it is one of ours.
const APPLICATION_ID: i64 = 0x4F45_514D;

/// The columns of one stored value. Which of them are set follows from the kind.
macro_rules! value_columns {
    ($prefix:literal) => {
        concat!(
            $prefix,
            "kind TEXT NOT NULL, ",
            $prefix,
            "text TEXT, ",
            $prefix,
            "number REAL, ",
            $prefix,
            "boolean INTEGER, ",
            $prefix,
            "language TEXT, ",
            $prefix,
            "blob BLOB"
        )
    };
}

/// The constraints of a property or payload field.
const CONSTRAINT_COLUMNS: &str = "kind TEXT NOT NULL, required INTEGER NOT NULL, \
    min_length INTEGER, max_length INTEGER, min_number REAL, max_number REAL, pattern TEXT";

/// Tables whose rows are facts: inserted once, never changed or removed.
const FACT_TABLES: [&str; 6] = [
    "events",
    "event_payload",
    "event_object_refs",
    "transactions",
    "transaction_actions",
    "transaction_metadata",
];

fn tables() -> String {
    let values = value_columns!("");
    let old_values = value_columns!("old_");
    let new_values = value_columns!("new_");
    let mut sql = format!(
        "CREATE TABLE meta (name TEXT PRIMARY KEY, value TEXT NOT NULL);

        CREATE TABLE object_types (name TEXT, version INTEGER, migration_marker TEXT,
            PRIMARY KEY (name, version));
        CREATE TABLE object_type_properties (name TEXT, version INTEGER, property TEXT,
            definition_name TEXT NOT NULL, {CONSTRAINT_COLUMNS},
            PRIMARY KEY (name, version, property));
        CREATE TABLE object_type_allowed (name TEXT, version INTEGER, property TEXT, value TEXT,
            PRIMARY KEY (name, version, property, value));
        CREATE TABLE object_type_relations (name TEXT, version INTEGER, relation TEXT,
            relation_type TEXT NOT NULL, min INTEGER NOT NULL, max INTEGER,
            PRIMARY KEY (name, version, relation));

        CREATE TABLE objects (id TEXT PRIMARY KEY, type_name TEXT NOT NULL,
            type_version INTEGER NOT NULL, version INTEGER NOT NULL,
            lifecycle_state TEXT NOT NULL, owner TEXT NOT NULL, permission_scope TEXT NOT NULL,
            retention_rule TEXT, comments_ref TEXT, attachments_ref TEXT);
        CREATE TABLE object_users (object_id TEXT REFERENCES objects (id), user_id TEXT,
            PRIMARY KEY (object_id, user_id));
        CREATE TABLE object_properties (object_id TEXT REFERENCES objects (id), name TEXT,
            {values}, PRIMARY KEY (object_id, name));
        CREATE TABLE object_relations (object_id TEXT REFERENCES objects (id),
            relation_type TEXT, target_id TEXT,
            PRIMARY KEY (object_id, relation_type, target_id));
        CREATE TABLE object_external_refs (object_id TEXT REFERENCES objects (id),
            system TEXT, key TEXT, PRIMARY KEY (object_id, system, key));

        CREATE TABLE event_types (name TEXT, version INTEGER, PRIMARY KEY (name, version));
        CREATE TABLE event_type_fields (name TEXT, version INTEGER, field TEXT,
            definition_name TEXT NOT NULL, {CONSTRAINT_COLUMNS},
            PRIMARY KEY (name, version, field));
        CREATE TABLE event_type_allowed (name TEXT, version INTEGER, field TEXT, value TEXT,
            PRIMARY KEY (name, version, field, value));

        CREATE TABLE events (append_sequence INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE,
            type_name TEXT NOT NULL, type_version INTEGER NOT NULL, occurred_at TEXT NOT NULL,
            recorded_at TEXT NOT NULL, source TEXT NOT NULL, correlation_id TEXT,
            causation_id TEXT);
        CREATE TABLE event_payload (append_sequence INTEGER
            REFERENCES events (append_sequence), name TEXT, {values},
            PRIMARY KEY (append_sequence, name));
        CREATE TABLE event_object_refs (append_sequence INTEGER
            REFERENCES events (append_sequence), object_id TEXT,
            PRIMARY KEY (append_sequence, object_id));

        CREATE TABLE transactions (append_index INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE,
            schema_version INTEGER NOT NULL, level TEXT NOT NULL, object_id TEXT NOT NULL,
            operation TEXT NOT NULL, {old_values}, {new_values}, actor TEXT NOT NULL,
            device TEXT NOT NULL, site TEXT, edit_timestamp TEXT NOT NULL,
            base_version INTEGER NOT NULL, resulting_version INTEGER NOT NULL,
            transaction_sequence INTEGER UNIQUE, server_receipt_time TEXT,
            prior_reference_kind TEXT, prior_reference TEXT, prior_transaction_hash TEXT,
            transaction_hash TEXT, rule_evaluated INTEGER NOT NULL, rule_event TEXT,
            rule_version TEXT, rule_result TEXT, signer TEXT, signer_role TEXT,
            signature_meaning TEXT, authentication_evidence TEXT, signed_revision INTEGER,
            reason TEXT, signing_timestamp TEXT, signature TEXT);
        CREATE TABLE transaction_actions (append_index INTEGER
            REFERENCES transactions (append_index), position INTEGER, action TEXT NOT NULL,
            PRIMARY KEY (append_index, position));
        CREATE TABLE transaction_metadata (append_index INTEGER
            REFERENCES transactions (append_index), name TEXT, value TEXT NOT NULL,
            PRIMARY KEY (append_index, name));
        "
    );
    for table in FACT_TABLES {
        for change in ["UPDATE", "DELETE"] {
            sql.push_str(&format!(
                "CREATE TRIGGER {table}_no_{lower} BEFORE {change} ON {table}
                 BEGIN SELECT RAISE(ABORT, '{table} is append-only'); END;\n",
                lower = change.to_ascii_lowercase()
            ));
        }
    }
    sql
}

/// Makes the layout in an empty file; refuses a file that is not ours or is newer.
pub(crate) fn check_and_create(
    connection: &mut Connection,
    created_at: &str,
) -> Result<(), StoreError> {
    let number = |connection: &Connection, sql: &str| -> Result<i64, StoreError> {
        Ok(connection.query_row(sql, [], |row| row.get(0))?)
    };
    let version = number(connection, "PRAGMA user_version")?;
    let application = number(connection, "PRAGMA application_id")?;
    if version != 0 {
        if application != APPLICATION_ID {
            return Err(StoreError::NotOpenEqms);
        }
        if version > SCHEMA_VERSION {
            return Err(StoreError::NewerLayout(version));
        }
        return Ok(());
    }
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if number(&transaction, "SELECT COUNT(*) FROM sqlite_master")? != 0 {
        return Err(StoreError::NotOpenEqms);
    }
    transaction.execute_batch(&tables())?;
    for (name, value) in [
        ("layout", SCHEMA_VERSION.to_string()),
        ("created_at", created_at.to_owned()),
    ] {
        transaction.execute("INSERT INTO meta VALUES (?1, ?2)", params![name, value])?;
    }
    transaction.execute_batch(&format!(
        "PRAGMA application_id = {APPLICATION_ID}; PRAGMA user_version = {SCHEMA_VERSION};"
    ))?;
    transaction.commit()?;
    Ok(())
}
