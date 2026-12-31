use super::*;
use open_eqms_event_engine::conformance as event_conformance;
use open_eqms_event_engine::storage::StorageProvider as EventStorage;
use open_eqms_event_engine::types::{
    AppendSequence, EventId, EventRecord, EventSource, EventTimestamp, EventTypeRef,
};
use open_eqms_object_runtime::conformance as object_conformance;
use open_eqms_object_runtime::storage::StorageProvider as ObjectStorage;
use open_eqms_object_runtime::types::{
    LifecycleState, ObjectId, ObjectTypeRef, OwnershipInfo, PermissionScopeRef,
};
use open_eqms_process_engine::conformance as process_conformance;
use open_eqms_runtime_contracts::PropertyValue;
use open_eqms_transaction_engine::conformance::{
    self as transaction_conformance, ConformanceCrypto, ScriptedTransactionIds,
};
use open_eqms_transaction_engine::storage::TransactionStore;
use open_eqms_transaction_engine::types::{
    ActorRef, AppendIndex, DeviceRef, OperationDescriptor, TransactionLevel,
    TransactionSchemaVersion, TransactionTimestamp,
};
use open_eqms_transaction_engine::{
    AppendTransactionRequest, AppendTransactionResult, TransactionEngine,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

fn memory() -> SqliteStore {
    SqliteStore::open_in_memory().expect("an in-memory database")
}

/// A database file of this test run, removed when the test is over.
struct File(PathBuf);

impl File {
    fn new(name: &str) -> Self {
        let file = File(
            std::env::temp_dir().join(format!("open-eqms-sqlite-{}-{name}.db", std::process::id())),
        );
        file.remove();
        file
    }

    fn open(&self) -> Result<SqliteStore, StoreError> {
        SqliteStore::open(&self.0, "2026-01-01T00:00:00Z")
    }

    fn remove(&self) {
        for end in ["", "-wal", "-shm"] {
            let mut path = self.0.clone().into_os_string();
            path.push(end);
            let _ = std::fs::remove_file(path);
        }
    }
}

impl Drop for File {
    fn drop(&mut self) {
        self.remove();
    }
}

fn record(id: &str, value: PropertyValue) -> ObjectRecord {
    ObjectRecord::new(
        ObjectId::new(id),
        ObjectTypeRef::new("test.thing", 1),
        BTreeMap::from([("value".to_owned(), value)]),
        BTreeSet::new(),
        LifecycleState::new("draft"),
        OwnershipInfo::new(ObjectId::new("owner"), BTreeSet::new()),
        PermissionScopeRef::new("scope"),
        Version::initial(),
        None,
        BTreeSet::new(),
        None,
        None,
    )
}

fn event(id: &str, sequence: u64) -> EventRecord {
    EventRecord::new(
        EventId::new(id),
        EventTypeRef::new("test.happened", 1),
        AppendSequence::new(sequence),
        EventTimestamp::new("2026-01-01T00:00:00Z"),
        EventTimestamp::new("2026-01-01T00:00:01Z"),
        EventSource::new("test"),
        BTreeSet::from([ObjectId::new("o-1")]),
        BTreeMap::from([("count".to_owned(), PropertyValue::Number(2.0))]),
        None,
        None,
    )
}

fn level2(object: &str) -> AppendTransactionRequest {
    AppendTransactionRequest {
        schema_version: TransactionSchemaVersion::new(1),
        level: TransactionLevel::Level2,
        object_id: ObjectId::new(object),
        operation: OperationDescriptor::new("test.change"),
        old_value: PropertyValue::Number(1.0),
        new_value: PropertyValue::Number(2.0),
        actor: ActorRef::new("actor"),
        device: DeviceRef::new("device"),
        site: None,
        edit_timestamp: TransactionTimestamp::new("2026-01-01T00:00:00Z"),
        base_version: Version::initial(),
        resulting_version: Version::new(2),
        server_receipt_time: Some(TransactionTimestamp::new("2026-01-01T00:00:01Z")),
        prior_reference: None,
        prior_transaction_hash: None,
        rule_evaluation: None,
        signer: None,
        signer_role: None,
        signature_meaning: None,
        authentication_evidence: None,
        signed_revision: None,
        reason: None,
        signing_timestamp: None,
        signature: None,
    }
}

/// Every row of every table, in a fixed order.
fn dump(file: &File) -> Vec<String> {
    let connection = Connection::open(&file.0).unwrap();
    let names: Vec<String> = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let mut lines = Vec::new();
    for name in names {
        let mut statement = connection
            .prepare(&format!("SELECT * FROM {name}"))
            .unwrap();
        let columns = statement.column_count();
        let mut rows: Vec<String> = statement
            .query_map([], |row| {
                let values: Vec<String> = (0..columns)
                    .map(|column| {
                        Ok(format!(
                            "{:?}",
                            row.get::<_, rusqlite::types::Value>(column)?
                        ))
                    })
                    .collect::<rusqlite::Result<_>>()?;
                Ok(format!("{name}: {}", values.join(" | ")))
            })
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        rows.sort();
        lines.extend(rows);
    }
    lines
}

fn value_of(store: &SqliteStore, id: &str) -> Option<PropertyValue> {
    ObjectStorage::get_object(store, &ObjectId::new(id))
        .expect("reading")
        .and_then(|record| record.properties.get("value").cloned())
}

#[test]
fn the_object_contract_holds() {
    object_conformance::run_all(memory);
    object_conformance::run_unit_of_work(memory);
}

#[test]
fn the_event_contract_holds() {
    event_conformance::run_all(memory);
}

#[test]
fn the_transaction_and_shared_transition_contracts_hold() {
    transaction_conformance::run_all(memory);
    transaction_conformance::run_canonical_hash(memory);
    process_conformance::run_all(memory);
}

#[test]
fn a_transaction_is_hashed_numbered_on_and_kept_after_reopening() {
    let file = File::new("transactions");
    let first = {
        let engine = TransactionEngine::new(
            file.open().unwrap(),
            ScriptedTransactionIds::new(&["t-1"]),
            ConformanceCrypto,
        );
        engine.append_transaction(level2("o-1")).expect("appending")
    };
    let store = file.open().unwrap();
    assert_eq!(store.highest_append_index().unwrap(), 1);
    let engine = TransactionEngine::new(
        store.clone(),
        ScriptedTransactionIds::new(&["t-2"]),
        ConformanceCrypto,
    );
    let second = engine.append_transaction(level2("o-2")).expect("appending");
    let (AppendTransactionResult::Committed(first), AppendTransactionResult::Committed(second)) =
        (first, second)
    else {
        panic!("independent appends are committed");
    };
    assert_eq!(second.record.append_index, AppendIndex::new(2));
    assert_eq!(
        TransactionStore::get_transaction(&store, &first.record.id).unwrap(),
        Some(first.record)
    );
}

#[test]
fn the_same_calls_make_the_same_rows() {
    let rows = |name: &str| -> Vec<String> {
        let file = File::new(name);
        {
            let mut store = file.open().unwrap();
            store
                .insert_object(record("o-1", PropertyValue::Number(1.0)))
                .unwrap();
            store.append_event(event("e-1", 1)).unwrap();
            TransactionEngine::new(store, ScriptedTransactionIds::new(&[]), ConformanceCrypto)
                .append_transaction(level2("o-1"))
                .unwrap();
        }
        dump(&file)
    };
    let first = rows("same-1");
    for table in ["objects", "events", "transactions"] {
        assert!(
            first
                .iter()
                .any(|line| line.starts_with(&format!("{table}: "))),
            "no row of {table} in {first:?}"
        );
    }
    assert_eq!(first, rows("same-2"));
}

#[test]
fn what_was_committed_is_there_after_reopening_and_nothing_else() {
    let file = File::new("reopen");
    {
        let mut store = file.open().expect("a new file");
        store
            .insert_object(record("o-1", PropertyValue::Number(1.0)))
            .unwrap();
        store.append_event(event("e-1", 7)).unwrap();
        // Staged and never committed: the program ends here.
        let unit = UnitOfWork::new("unit");
        ObjectStorage::begin_unit_of_work(&mut store, &unit).unwrap();
        let mut staged = record("o-1", PropertyValue::Number(2.0));
        staged.version = Version::new(2);
        store
            .replace_object_in_unit_of_work(&unit, staged, Version::initial())
            .unwrap();
    }
    let store = file.open().expect("the same file again");
    assert_eq!(value_of(&store, "o-1"), Some(PropertyValue::Number(1.0)));
    assert_eq!(
        EventStorage::get_event(&store, &EventId::new("e-1")).unwrap(),
        Some(event("e-1", 7))
    );
    assert_eq!(store.highest_event_append_sequence().unwrap(), 7);
}

#[test]
fn events_cannot_be_changed_or_removed_even_with_sql() {
    let file = File::new("facts");
    let mut store = file.open().unwrap();
    store.append_event(event("e-1", 1)).unwrap();
    TransactionEngine::new(store, ScriptedTransactionIds::new(&[]), ConformanceCrypto)
        .append_transaction(level2("o-1"))
        .unwrap();
    let connection = Connection::open(&file.0).unwrap();
    for sql in [
        "UPDATE events SET source = 'other'",
        "DELETE FROM events",
        "UPDATE event_payload SET number = 3",
        "DELETE FROM event_object_refs",
        "UPDATE transactions SET actor = 'other'",
        "DELETE FROM transactions",
    ] {
        let refused = connection.execute(sql, []).unwrap_err().to_string();
        assert!(refused.contains("append-only"), "{sql}: {refused}");
    }
}

#[test]
fn another_database_and_a_newer_layout_are_refused_and_left_alone() {
    let other = File::new("other");
    let connection = Connection::open(&other.0).unwrap();
    connection
        .execute_batch("CREATE TABLE notes (text TEXT); INSERT INTO notes VALUES ('keep');")
        .unwrap();
    drop(connection);
    let before = std::fs::read(&other.0).unwrap();
    assert_eq!(other.open().err(), Some(StoreError::NotOpenEqms));
    assert_eq!(std::fs::read(&other.0).unwrap(), before);

    let newer = File::new("newer");
    drop(newer.open().unwrap());
    let connection = Connection::open(&newer.0).unwrap();
    connection
        .execute_batch("PRAGMA user_version = 99;")
        .unwrap();
    drop(connection);
    assert_eq!(newer.open().err(), Some(StoreError::NewerLayout(99)));
}

#[test]
fn awkward_numbers_come_back_as_they_were_written() {
    let mut store = memory();
    let numbers = [
        -0.0,
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::NEG_INFINITY,
        0.1 + 0.2,
    ];
    for (index, number) in numbers.into_iter().enumerate() {
        let id = format!("o-{index}");
        store
            .insert_object(record(&id, PropertyValue::Number(number)))
            .unwrap();
        let Some(PropertyValue::Number(back)) = value_of(&store, &id) else {
            panic!("no number for {number}");
        };
        assert_eq!(back.to_bits(), number.to_bits(), "{number}");
    }
    store
        .insert_object(record("o-nan", PropertyValue::Number(f64::NAN)))
        .unwrap();
    assert!(matches!(
        value_of(&store, "o-nan"),
        Some(PropertyValue::Number(number)) if number.is_nan()
    ));
}

#[test]
fn a_second_unit_of_work_is_refused_while_one_is_open() {
    let mut store = memory();
    ObjectStorage::begin_unit_of_work(&mut store, &UnitOfWork::new("one")).unwrap();
    assert!(ObjectStorage::begin_unit_of_work(&mut store, &UnitOfWork::new("two")).is_err());
    ObjectStorage::rollback_unit_of_work(&mut store, &UnitOfWork::new("one")).unwrap();
    ObjectStorage::begin_unit_of_work(&mut store, &UnitOfWork::new("two")).unwrap();
}

#[test]
fn no_engine_depends_on_this_crate() {
    let runtime = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    for engine in [
        "runtime-contracts",
        "object-runtime",
        "event-engine",
        "transaction-engine",
        "process-engine",
        "query-engine",
        "security",
    ] {
        let manifest = std::fs::read_to_string(runtime.join(engine).join("Cargo.toml")).unwrap();
        assert!(!manifest.contains("sqlite"), "{engine}");
    }
}

/// Figures, not a check: run with `--release -- --ignored --nocapture`.
#[test]
#[ignore = "measures speed on this machine"]
fn speed_of_writing_and_reading() {
    let file = File::new("speed");
    let mut store = file.open().unwrap();
    let count = 1_000;
    let started = std::time::Instant::now();
    for index in 0..count {
        store
            .insert_object(record(&format!("o-{index:05}"), PropertyValue::Number(1.0)))
            .unwrap();
    }
    let written = started.elapsed();
    let started = std::time::Instant::now();
    let mut seen = 0;
    store
        .visit_objects(&mut |_| {
            seen += 1;
            Ok(())
        })
        .unwrap();
    let read = started.elapsed();
    assert_eq!(seen, count);
    println!("{count} objects: written one commit each in {written:?}, all read in {read:?}");
}
