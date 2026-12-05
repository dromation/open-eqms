//! Conformance suite for the shared transition boundary ([`SharedTransitionStore`]).
//!
//! A store that serves both Object Runtime and Transaction Engine and offers the shared
//! commit (ADR-0002) must make an Object update and its Transaction record visible
//! together or not at all. [`run_all`] checks that through the Process Engine and by
//! staging directly through Object Runtime and Transaction Engine over clones of the same
//! store, as an orchestrating caller does.
//!
//! The commit failure used here needs no provider hook: the Object is changed
//! independently between staging and commit, which every conforming store must reject.
//!
//! Compiled for this crate's own tests and, for other crates, behind the `conformance`
//! feature. It is test code: a failing check panics with the name of the case.

use crate::{
    current_node_property_key, last_transaction_property_key,
    process_transition_event_type_definition, schema_version_property_key, ProcessDefinition,
    ProcessDefinitionId, ProcessEngine, ProcessNodeId, ProcessTransition, SharedTransitionStore,
    TransitionConsistencyStatus, TransitionRequest,
};
use open_eqms_event_engine::errors::{EventEngineError, EventEngineResult};
use open_eqms_event_engine::storage::{
    AppendSequenceGenerator, EventIdGenerator, StorageProvider as EventStorageProvider,
};
use open_eqms_event_engine::types::{
    AppendSequence, EventId, EventRecord, EventTypeDefinition, EventTypeRef,
};
use open_eqms_object_runtime::storage::{
    ObjectIdGenerator, StorageProvider as ObjectStorageProvider,
};
use open_eqms_object_runtime::types::{
    LifecycleState, ObjectId, ObjectRecord, ObjectTypeDefinition, ObjectTypeRef, OwnershipInfo,
    PermissionScopeRef, PropertyChange, PropertyDefinition, PropertyValue, PropertyValueKind,
    StructuralConstraints, Version,
};
use open_eqms_object_runtime::{
    CreateObjectRequest, ObjectChanges, ObjectRuntime, UpdateObjectRequest,
};
use open_eqms_runtime_contracts::UnitOfWork;
use open_eqms_transaction_engine::crypto::CryptographicProvider;
use open_eqms_transaction_engine::errors::TransactionEngineError;
use open_eqms_transaction_engine::storage::{TransactionIdGenerator, TransactionStore};
use open_eqms_transaction_engine::types::{
    ActorRef, AppendIndex, CryptographicSignature, DeviceRef, OperationDescriptor, PriorReference,
    SignedRevision, SignerRef, TransactionHash, TransactionId, TransactionLevel, TransactionRecord,
    TransactionSchemaVersion, TransactionTimestamp,
};
use open_eqms_transaction_engine::{AppendTransactionRequest, TransactionEngine};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

/// Names of the cases run by [`run_all`], in order.
pub const CASES: [&str; 7] = [
    "transition_commits_state_and_audit_together",
    "next_transition_chains_and_numbers_on",
    "staged_writes_are_invisible_until_commit",
    "rollback_discards_state_and_audit",
    "stale_object_fails_the_whole_commit",
    "unknown_unit_of_work_cannot_commit",
    "same_calls_produce_the_same_state",
];

/// Runs every case against fresh stores made by `make`. Clones of one store must share
/// its state. Panics on the first failure, naming the case.
pub fn run_all<S, F>(make: F)
where
    S: ObjectStorageProvider + TransactionStore + SharedTransitionStore + Clone,
    F: Fn() -> S,
{
    transition_commits_state_and_audit_together(make());
    next_transition_chains_and_numbers_on(make());
    staged_writes_are_invisible_until_commit(make());
    rollback_discards_state_and_audit(make());
    stale_object_fails_the_whole_commit(make());
    unknown_unit_of_work_cannot_commit(make());
    same_calls_produce_the_same_state(make(), make());
}

/// Counts up: `<prefix>-1`, `<prefix>-2`, ... Clones share the counter.
#[derive(Clone)]
pub struct Counter {
    prefix: &'static str,
    next: Arc<Mutex<u64>>,
}

impl Counter {
    /// Creates a counter starting at 1.
    pub fn new(prefix: &'static str) -> Self {
        Self {
            prefix,
            next: Arc::new(Mutex::new(0)),
        }
    }

    fn step(&self) -> u64 {
        let mut next = self.next.lock().expect("conformance counter");
        *next += 1;
        *next
    }

    fn label(&self) -> String {
        format!("{}-{}", self.prefix, self.step())
    }
}

impl ObjectIdGenerator for Counter {
    fn next_id(&mut self) -> ObjectId {
        ObjectId::new(self.label())
    }
}

impl EventIdGenerator for Counter {
    fn next_id(&mut self) -> EventId {
        EventId::new(self.label())
    }
}

impl AppendSequenceGenerator for Counter {
    fn next_sequence(&mut self) -> AppendSequence {
        AppendSequence::new(self.step())
    }
}

impl TransactionIdGenerator for Counter {
    fn next_id(&mut self) -> TransactionId {
        TransactionId::new(self.label())
    }
}

/// Deterministic, test-only Cryptographic Provider (FNV-1a). Not a real algorithm.
#[derive(Clone, Copy, Debug, Default)]
pub struct ConformanceCrypto;

impl CryptographicProvider for ConformanceCrypto {
    fn hash(&mut self, canonical_content: &[u8]) -> Result<TransactionHash, String> {
        let mut hash = 0xcbf29ce484222325_u64;
        for byte in canonical_content {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        Ok(TransactionHash::new(format!("conformance-{hash:016x}")))
    }

    fn verify(
        &mut self,
        _signed_revision: &SignedRevision,
        _signer: &SignerRef,
        _signature: &CryptographicSignature,
    ) -> Result<bool, String> {
        Ok(false)
    }
}

/// Minimal in-memory Business Event Log, only so the Process Engine can append its
/// `process.transitioned` Event; the Event Engine has its own suite.
#[derive(Clone, Default)]
pub struct ConformanceEventStore {
    inner: Arc<Mutex<EventLog>>,
}

#[derive(Default)]
struct EventLog {
    types: BTreeMap<EventTypeRef, EventTypeDefinition>,
    events: BTreeMap<AppendSequence, EventRecord>,
}

impl ConformanceEventStore {
    fn log(&self) -> std::sync::MutexGuard<'_, EventLog> {
        self.inner.lock().expect("conformance event store")
    }
}

impl EventStorageProvider for ConformanceEventStore {
    fn get_type(
        &self,
        event_type: &EventTypeRef,
    ) -> EventEngineResult<Option<EventTypeDefinition>> {
        Ok(self.log().types.get(event_type).cloned())
    }

    fn insert_type(&mut self, definition: EventTypeDefinition) -> EventEngineResult<()> {
        self.log()
            .types
            .insert(definition.type_ref.clone(), definition);
        Ok(())
    }

    fn get_event(&self, event_id: &EventId) -> EventEngineResult<Option<EventRecord>> {
        Ok(self
            .log()
            .events
            .values()
            .find(|record| &record.id == event_id)
            .cloned())
    }

    fn event_exists(&self, event_id: &EventId) -> EventEngineResult<bool> {
        Ok(self.get_event(event_id)?.is_some())
    }

    fn append_event(&mut self, record: EventRecord) -> EventEngineResult<()> {
        let mut log = self.log();
        if log.events.contains_key(&record.append_sequence) {
            return Err(EventEngineError::AppendSequenceConflict {
                append_sequence: record.append_sequence,
            });
        }
        log.events.insert(record.append_sequence, record);
        Ok(())
    }

    fn read_sequence_range(
        &self,
        start: AppendSequence,
        max: usize,
    ) -> EventEngineResult<Vec<EventRecord>> {
        Ok(self
            .log()
            .events
            .range(start..)
            .take(max)
            .map(|(_, record)| record.clone())
            .collect())
    }
}

type Engine<S> =
    ProcessEngine<S, Counter, ConformanceEventStore, Counter, Counter, Counter, ConformanceCrypto>;

/// The engine, plus an Object Runtime and a Transaction Engine over clones of the same
/// store, used to stage writes directly.
struct Setup<S>
where
    S: ObjectStorageProvider + TransactionStore + SharedTransitionStore + Clone,
{
    engine: Engine<S>,
    store: S,
    objects: ObjectRuntime<S, Counter>,
    transactions: TransactionEngine<S, Counter, ConformanceCrypto>,
}

fn setup<S>(store: S) -> Setup<S>
where
    S: ObjectStorageProvider + TransactionStore + SharedTransitionStore + Clone,
{
    let object_ids = Counter::new("conformance-object");
    let transaction_ids = Counter::new("conformance-tx");
    let engine = ProcessEngine::new(
        store.clone(),
        object_ids.clone(),
        ConformanceEventStore::default(),
        Counter::new("conformance-event"),
        Counter::new("conformance-sequence"),
        transaction_ids.clone(),
        ConformanceCrypto,
    );
    engine
        .register_process_definition(definition())
        .expect("conformance: process definition");
    engine
        .register_object_type(object_type())
        .expect("conformance: object type");
    engine
        .register_event_type(process_transition_event_type_definition())
        .expect("conformance: event type");
    Setup {
        objects: ObjectRuntime::new(store.clone(), object_ids),
        transactions: TransactionEngine::new(store.clone(), transaction_ids, ConformanceCrypto),
        engine,
        store,
    }
}

fn definition_id() -> ProcessDefinitionId {
    ProcessDefinitionId::new("conformance-review")
}

fn node(value: &str) -> ProcessNodeId {
    ProcessNodeId::new(value)
}

fn definition() -> ProcessDefinition {
    ProcessDefinition::new(
        definition_id(),
        Version::new(1),
        BTreeSet::from([node("draft"), node("approved")]),
        vec![ProcessTransition::new(
            node("draft"),
            node("approved"),
            "approve",
        )],
        BTreeSet::from([node("draft")]),
    )
}

fn object_type() -> ObjectTypeDefinition {
    let text = |name: String| {
        (
            name.clone(),
            PropertyDefinition::new(
                name,
                PropertyValueKind::Text,
                false,
                StructuralConstraints::default(),
            ),
        )
    };
    let current = current_node_property_key(&definition_id());
    ObjectTypeDefinition::new(
        ObjectTypeRef::new("conformance.asset", 1),
        BTreeMap::from([
            text("serial".to_owned()),
            text(last_transaction_property_key(&definition_id())),
            text(schema_version_property_key(&definition_id())),
            (
                current.clone(),
                PropertyDefinition::new(
                    current,
                    PropertyValueKind::EnumValue,
                    false,
                    StructuralConstraints::default(),
                ),
            ),
        ]),
        BTreeMap::new(),
        None,
    )
}

fn create_asset<S>(setup: &Setup<S>, serial: &str) -> ObjectRecord
where
    S: ObjectStorageProvider + TransactionStore + SharedTransitionStore + Clone,
{
    setup
        .engine
        .create_object(CreateObjectRequest {
            object_type: ObjectTypeRef::new("conformance.asset", 1),
            properties: BTreeMap::from([("serial".to_owned(), plain(serial))]),
            relations: BTreeSet::new(),
            lifecycle_state: LifecycleState::new("active"),
            ownership: OwnershipInfo::new(ObjectId::new("owner-1"), BTreeSet::new()),
            permission_scope: PermissionScopeRef::new("scope-1"),
            retention_rule: None,
            external_references: BTreeSet::new(),
            comments_ref: None,
            attachments_ref: None,
        })
        .expect("conformance: creating an asset")
        .record
}

fn plain(value: &str) -> PropertyValue {
    PropertyValue::Text {
        value: value.to_owned(),
        language: None,
    }
}

fn transition(object_id: &ObjectId, to: &str, unit: &str) -> TransitionRequest {
    TransitionRequest {
        object_id: object_id.clone(),
        definition_id: definition_id(),
        schema_version: Version::new(1),
        to: node(to),
        actor: ActorRef::new("actor-1"),
        device: DeviceRef::new("device-1"),
        site: None,
        edit_timestamp: TransactionTimestamp::new("2026-07-15T10:00:00Z"),
        server_receipt_time: TransactionTimestamp::new("2026-07-15T10:00:01Z"),
        unit_of_work: UnitOfWork::new(unit),
    }
}

fn reserial(record: &ObjectRecord, serial: &str) -> UpdateObjectRequest {
    let mut changes = ObjectChanges::default();
    changes
        .property_changes
        .insert("serial".to_owned(), PropertyChange::Set(plain(serial)));
    UpdateObjectRequest {
        object_id: record.id.clone(),
        base_version: record.version,
        changes,
    }
}

fn audit_for(record: &ObjectRecord) -> AppendTransactionRequest {
    AppendTransactionRequest {
        schema_version: TransactionSchemaVersion::new(1),
        level: TransactionLevel::Level2,
        object_id: record.id.clone(),
        operation: OperationDescriptor::new("conformance.reserial"),
        old_value: plain("old"),
        new_value: plain("new"),
        actor: ActorRef::new("actor-1"),
        device: DeviceRef::new("device-1"),
        site: None,
        edit_timestamp: TransactionTimestamp::new("2026-07-15T10:00:00Z"),
        base_version: record.version,
        resulting_version: record.version.next(),
        server_receipt_time: Some(TransactionTimestamp::new("2026-07-15T10:00:01Z")),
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

/// Stages an Object update and its Level 2 Transaction in `unit`; returns the staged
/// Transaction's identity.
fn stage_both<S>(
    setup: &Setup<S>,
    record: &ObjectRecord,
    unit: &UnitOfWork,
    case: &str,
) -> TransactionId
where
    S: ObjectStorageProvider + TransactionStore + SharedTransitionStore + Clone,
{
    setup
        .objects
        .update_object_in_unit_of_work(reserial(record, "staged"), unit)
        .expect(case);
    match setup
        .transactions
        .append_transaction_in_unit_of_work(audit_for(record), unit)
        .expect(case)
    {
        open_eqms_transaction_engine::AppendTransactionResult::Staged(staged) => {
            staged.transaction_id
        }
        open_eqms_transaction_engine::AppendTransactionResult::Committed(_) => {
            panic!("{case}: a Unit-of-Work append must be staged, not committed")
        }
    }
}

fn log<S>(setup: &Setup<S>) -> Vec<TransactionRecord>
where
    S: ObjectStorageProvider + TransactionStore + SharedTransitionStore + Clone,
{
    setup
        .engine
        .read_transaction_range(AppendIndex::first(), 10_000)
        .expect("conformance: reading the transaction log")
        .transactions
}

fn transition_commits_state_and_audit_together<S>(store: S)
where
    S: ObjectStorageProvider + TransactionStore + SharedTransitionStore + Clone,
{
    let case = "transition_commits_state_and_audit_together";
    let setup = setup(store);
    let asset = create_asset(&setup, "SN-1");

    let outcome = setup
        .engine
        .record_transition(transition(&asset.id, "draft", "uow-1"))
        .expect(case);

    assert_eq!(
        outcome.consistency_status,
        TransitionConsistencyStatus::Complete,
        "{case}"
    );
    let object = setup.engine.read_object(&asset.id).expect(case);
    assert_eq!(object.version, Version::new(2), "{case}: object updated");
    assert_eq!(
        object
            .properties
            .get(&current_node_property_key(&definition_id())),
        Some(&PropertyValue::EnumValue("draft".to_owned())),
        "{case}"
    );
    assert_eq!(
        object
            .properties
            .get(&last_transaction_property_key(&definition_id())),
        Some(&plain(outcome.transaction_id.as_str())),
        "{case}: object points at its audit record"
    );
    let audit = log(&setup);
    assert_eq!(audit.len(), 1, "{case}: one audit record");
    assert_eq!(audit[0].id, outcome.transaction_id, "{case}");
    assert_eq!(audit[0].append_index, AppendIndex::first(), "{case}");
    assert!(audit[0].transaction_hash.is_some(), "{case}: Level 2 hash");
    assert_eq!(
        (audit[0].base_version, audit[0].resulting_version),
        (Version::initial(), Version::new(2)),
        "{case}: audit matches the state change"
    );
}

fn next_transition_chains_and_numbers_on<S>(store: S)
where
    S: ObjectStorageProvider + TransactionStore + SharedTransitionStore + Clone,
{
    let case = "next_transition_chains_and_numbers_on";
    let setup = setup(store);
    let asset = create_asset(&setup, "SN-1");
    let first = setup
        .engine
        .record_transition(transition(&asset.id, "draft", "uow-1"))
        .expect(case);
    let second = setup
        .engine
        .record_transition(transition(&asset.id, "approved", "uow-2"))
        .expect(case);

    let audit = log(&setup);
    assert_eq!(
        audit
            .iter()
            .map(|record| record.append_index.value())
            .collect::<Vec<_>>(),
        vec![1, 2],
        "{case}"
    );
    assert_eq!(
        audit[1].prior_reference,
        Some(PriorReference::Transaction(first.transaction_id)),
        "{case}: chained to the previous transition"
    );
    assert_eq!(audit[1].id, second.transaction_id, "{case}");
    assert_eq!(
        setup.engine.read_object(&asset.id).expect(case).version,
        Version::new(3),
        "{case}"
    );
}

fn staged_writes_are_invisible_until_commit<S>(store: S)
where
    S: ObjectStorageProvider + TransactionStore + SharedTransitionStore + Clone,
{
    let case = "staged_writes_are_invisible_until_commit";
    let setup = setup(store);
    let asset = create_asset(&setup, "SN-1");
    let unit = UnitOfWork::new("uow-direct");
    setup.store.begin_shared_transition(&unit).expect(case);
    let staged = stage_both(&setup, &asset, &unit, case);

    assert_eq!(
        setup.engine.read_object(&asset.id).expect(case),
        asset,
        "{case}: object"
    );
    assert!(
        matches!(
            setup.transactions.read_transaction(&staged),
            Err(TransactionEngineError::TransactionNotFound { .. })
        ),
        "{case}: transaction"
    );
    assert!(log(&setup).is_empty(), "{case}: log");

    setup
        .store
        .commit_shared_transition(&unit, &mut ConformanceCrypto)
        .expect(case);
    assert_eq!(
        setup.engine.read_object(&asset.id).expect(case).version,
        Version::new(2),
        "{case}: object after commit"
    );
    let committed = setup.transactions.read_transaction(&staged).expect(case);
    assert_eq!(
        committed.append_index,
        AppendIndex::first(),
        "{case}: numbered at commit"
    );
    assert!(
        committed.transaction_hash.is_some(),
        "{case}: hashed at commit"
    );
}

fn rollback_discards_state_and_audit<S>(store: S)
where
    S: ObjectStorageProvider + TransactionStore + SharedTransitionStore + Clone,
{
    let case = "rollback_discards_state_and_audit";
    let setup = setup(store);
    let asset = create_asset(&setup, "SN-1");
    let unit = UnitOfWork::new("uow-rollback");
    setup.store.begin_shared_transition(&unit).expect(case);
    let staged = stage_both(&setup, &asset, &unit, case);

    setup.store.rollback_shared_transition(&unit).expect(case);

    assert_eq!(
        setup.engine.read_object(&asset.id).expect(case),
        asset,
        "{case}"
    );
    assert!(
        setup.transactions.read_transaction(&staged).is_err(),
        "{case}"
    );
    let outcome = setup
        .engine
        .record_transition(transition(&asset.id, "draft", "uow-after"))
        .expect(case);
    assert_eq!(
        setup
            .transactions
            .read_transaction(&outcome.transaction_id)
            .expect(case)
            .append_index,
        AppendIndex::first(),
        "{case}: no numbering was used up"
    );
}

fn stale_object_fails_the_whole_commit<S>(store: S)
where
    S: ObjectStorageProvider + TransactionStore + SharedTransitionStore + Clone,
{
    let case = "stale_object_fails_the_whole_commit";
    let setup = setup(store);
    let asset = create_asset(&setup, "SN-1");
    let unit = UnitOfWork::new("uow-stale");
    setup.store.begin_shared_transition(&unit).expect(case);
    let staged = stage_both(&setup, &asset, &unit, case);
    let independent = setup
        .objects
        .update_object(reserial(&asset, "independent"))
        .expect(case);

    assert!(
        setup
            .store
            .commit_shared_transition(&unit, &mut ConformanceCrypto)
            .is_err(),
        "{case}: the staged object write is based on an older version"
    );
    assert_eq!(
        setup.engine.read_object(&asset.id).expect(case),
        independent,
        "{case}: the independent update stands"
    );
    assert!(
        setup.transactions.read_transaction(&staged).is_err(),
        "{case}: no audit record without its state change"
    );
    assert!(log(&setup).is_empty(), "{case}: log unchanged");
}

fn unknown_unit_of_work_cannot_commit<S>(store: S)
where
    S: ObjectStorageProvider + TransactionStore + SharedTransitionStore + Clone,
{
    let case = "unknown_unit_of_work_cannot_commit";
    let setup = setup(store);

    assert!(
        setup
            .store
            .commit_shared_transition(&UnitOfWork::new("never-begun"), &mut ConformanceCrypto)
            .is_err(),
        "{case}"
    );
    assert!(log(&setup).is_empty(), "{case}");
}

fn same_calls_produce_the_same_state<S>(first: S, second: S)
where
    S: ObjectStorageProvider + TransactionStore + SharedTransitionStore + Clone,
{
    let case = "same_calls_produce_the_same_state";
    let run = |store: S| {
        let setup = setup(store);
        let asset = create_asset(&setup, "SN-1");
        setup
            .engine
            .record_transition(transition(&asset.id, "draft", "uow-1"))
            .expect(case);
        setup
            .engine
            .record_transition(transition(&asset.id, "approved", "uow-2"))
            .expect(case);
        (
            setup.engine.read_object(&asset.id).expect(case),
            log(&setup),
        )
    };

    assert_eq!(run(first), run(second), "{case}");
}
