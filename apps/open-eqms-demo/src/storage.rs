use open_eqms_event_engine::errors::{EventEngineError, EventEngineResult, MetadataError};
use open_eqms_event_engine::storage::StorageProvider as EventStorageProvider;
use open_eqms_event_engine::types::{
    AppendSequence, EventId, EventRecord, EventTypeDefinition, EventTypeRef,
};
use open_eqms_object_runtime::errors::{ObjectRuntimeError, ObjectRuntimeResult};
use open_eqms_object_runtime::storage::StorageProvider as ObjectStorageProvider;
use open_eqms_object_runtime::types::{
    ObjectId, ObjectRecord, ObjectTypeDefinition, ObjectTypeRef, Version,
};
use open_eqms_process_engine::{ProcessEngineError, ProcessEngineResult, SharedTransitionStore};
use open_eqms_runtime_contracts::{PropertyValue, UnitOfWork};
use open_eqms_storage_sqlite::{Snapshot, SqliteStore};
use open_eqms_transaction_engine::crypto::CryptographicProvider;
use open_eqms_transaction_engine::errors::{TransactionEngineError, TransactionEngineResult};
use open_eqms_transaction_engine::storage::{
    finalize_prepared_transaction, PreparedTransaction, TransactionStore,
};
use open_eqms_transaction_engine::types::{AppendIndex, TransactionRecord, TransactionSequence};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

/// A text, in small letters of ASCII, to the Objects that hold it.
type TextIndex = BTreeMap<String, BTreeSet<ObjectId>>;

fn text_of<'a>(record: &'a ObjectRecord, property: &str) -> Option<&'a str> {
    match record.properties.get(property) {
        Some(PropertyValue::Text { value, .. }) => Some(value),
        _ => None,
    }
}

#[derive(Clone, Default)]
pub struct DemoObjectAndTransactionStore {
    inner: Arc<Mutex<DemoObjectAndTransactionState>>,
}

struct DemoObjectAndTransactionState {
    object_types: BTreeMap<ObjectTypeRef, ObjectTypeDefinition>,
    objects: BTreeMap<ObjectId, ObjectRecord>,
    /// The Objects written since the history last asked, so that it need not look through
    /// all of them after every command.
    changed: BTreeSet<ObjectId>,
    /// Who holds which text in a property, for the types and properties that have been
    /// asked for; kept up to date with every write.
    texts: BTreeMap<(ObjectTypeRef, String), TextIndex>,
    pending_units: BTreeMap<UnitOfWork, PendingUnit>,
    transactions: BTreeMap<open_eqms_transaction_engine::types::TransactionId, TransactionRecord>,
    transaction_order: BTreeMap<AppendIndex, open_eqms_transaction_engine::types::TransactionId>,
    next_append_index: u64,
    next_transaction_sequence: u64,
    fail_next_transaction_append: bool,
    fail_next_transaction_stage: bool,
    fail_next_transaction_commit: bool,
}

impl Default for DemoObjectAndTransactionState {
    fn default() -> Self {
        Self {
            object_types: BTreeMap::new(),
            objects: BTreeMap::new(),
            changed: BTreeSet::new(),
            texts: BTreeMap::new(),
            pending_units: BTreeMap::new(),
            transactions: BTreeMap::new(),
            transaction_order: BTreeMap::new(),
            next_append_index: 1,
            next_transaction_sequence: 1,
            fail_next_transaction_append: false,
            fail_next_transaction_stage: false,
            fail_next_transaction_commit: false,
        }
    }
}

#[derive(Clone, Default)]
struct PendingUnit {
    object_replacements: Vec<(ObjectRecord, Version)>,
    transactions: Vec<PreparedTransaction>,
}

impl DemoObjectAndTransactionStore {
    pub fn begin_shared_unit_of_work(&self, unit_of_work: &UnitOfWork) -> Result<(), String> {
        let mut inner = self.lock_string()?;
        inner.pending_units.entry(unit_of_work.clone()).or_default();
        Ok(())
    }

    pub fn commit_shared_unit_of_work<C>(
        &self,
        unit_of_work: &UnitOfWork,
        cryptographic_provider: &mut C,
    ) -> TransactionEngineResult<()>
    where
        C: CryptographicProvider,
    {
        let mut inner = self.lock_transaction()?;
        let mark = inner.mark(Some(unit_of_work));
        let result = inner.commit_shared_unit_of_work(unit_of_work, cryptographic_provider);
        if result.is_err() {
            inner.undo(mark);
        }
        result
    }

    pub fn rollback_shared_unit_of_work(&self, unit_of_work: &UnitOfWork) -> Result<(), String> {
        let mut inner = self.lock_string()?;
        inner
            .pending_units
            .remove(unit_of_work)
            .ok_or_else(|| format!("unit of work is not active: {unit_of_work}"))?;
        Ok(())
    }

    pub fn fail_next_transaction_append(&self) {
        self.inner
            .lock()
            .expect("demo store lock poisoned")
            .fail_next_transaction_append = true;
    }

    pub fn fail_next_transaction_stage(&self) {
        self.inner
            .lock()
            .expect("demo store lock poisoned")
            .fail_next_transaction_stage = true;
    }

    pub fn fail_next_transaction_commit(&self) {
        self.inner
            .lock()
            .expect("demo store lock poisoned")
            .fail_next_transaction_commit = true;
    }

    /// The Objects of one type whose property is this text, capitals of ASCII aside. The
    /// first question about a property makes its index; the next ones cost little however
    /// many Objects there are.
    pub fn with_text(
        &self,
        object_type: &ObjectTypeRef,
        property: &str,
        value: &str,
    ) -> Vec<ObjectRecord> {
        let mut inner = self.inner.lock().expect("demo store lock poisoned");
        let inner = &mut *inner;
        let objects = &inner.objects;
        let index = inner
            .texts
            .entry((object_type.clone(), property.to_owned()))
            .or_insert_with(|| {
                let mut index = TextIndex::new();
                for record in objects.values() {
                    if record.object_type == *object_type {
                        if let Some(text) = text_of(record, property) {
                            index
                                .entry(text.to_ascii_lowercase())
                                .or_default()
                                .insert(record.id.clone());
                        }
                    }
                }
                index
            });
        index
            .get(&value.to_ascii_lowercase())
            .into_iter()
            .flatten()
            .filter_map(|id| objects.get(id).cloned())
            .collect()
    }

    /// The highest Append Index, 0 when there is no Transaction.
    pub fn last_append_index(&self) -> u64 {
        let inner = self.inner.lock().expect("demo object store lock poisoned");
        inner
            .transaction_order
            .keys()
            .next_back()
            .map_or(0, |last| last.value())
    }

    /// Puts the kept form of a Transaction in place of the one computed again (ADR-0015).
    pub fn take_kept(&self, record: TransactionRecord) {
        let mut inner = self.inner.lock().expect("demo object store lock poisoned");
        if let Some(held) = inner.transactions.get_mut(&record.id) {
            *held = record;
        }
    }

    /// The registered Object Types, for a copy of the whole state.
    pub fn object_type_definitions(&self) -> Vec<ObjectTypeDefinition> {
        let inner = self.inner.lock().expect("demo store lock poisoned");
        inner.object_types.values().cloned().collect()
    }

    /// The Objects written since this was last asked, as they are now, in identity order.
    pub fn take_changed(&self) -> Vec<ObjectRecord> {
        let mut inner = self.inner.lock().expect("demo store lock poisoned");
        let changed = std::mem::take(&mut inner.changed);
        changed
            .iter()
            .filter_map(|id| inner.objects.get(id).cloned())
            .collect()
    }

    pub fn object_count(&self) -> usize {
        self.inner
            .lock()
            .expect("demo store lock poisoned")
            .objects
            .len()
    }

    pub fn transaction_count(&self) -> usize {
        self.inner
            .lock()
            .expect("demo store lock poisoned")
            .transactions
            .len()
    }

    fn lock_string(&self) -> Result<MutexGuard<'_, DemoObjectAndTransactionState>, String> {
        self.inner
            .lock()
            .map_err(|_| "demo object/transaction store lock poisoned".to_owned())
    }

    fn lock_object(&self) -> ObjectRuntimeResult<MutexGuard<'_, DemoObjectAndTransactionState>> {
        self.inner
            .lock()
            .map_err(|_| object_storage_failure("demo object/transaction store lock poisoned"))
    }

    fn lock_transaction(
        &self,
    ) -> TransactionEngineResult<MutexGuard<'_, DemoObjectAndTransactionState>> {
        self.inner
            .lock()
            .map_err(|_| transaction_storage_failure("demo object/transaction store lock poisoned"))
    }
}

/// What a failed commit must put back. Taking this instead of cloning the whole state keeps
/// a commit proportional to its own size, not to everything recorded so far. Objects need no
/// entry: they are written only after every transaction of the unit has been appended.
struct StateMark {
    next_append_index: u64,
    next_transaction_sequence: u64,
    flags: (bool, bool, bool),
    pending: Option<(UnitOfWork, PendingUnit)>,
}

impl DemoObjectAndTransactionState {
    /// Every write of an Object goes through here.
    fn put(&mut self, record: ObjectRecord) {
        for ((object_type, property), index) in &mut self.texts {
            if record.object_type != *object_type {
                continue;
            }
            let before = self.objects.get(&record.id);
            if let Some(old) = before.and_then(|before| text_of(before, property)) {
                if let Some(holders) = index.get_mut(&old.to_ascii_lowercase()) {
                    holders.remove(&record.id);
                }
            }
            if let Some(new) = text_of(&record, property) {
                index
                    .entry(new.to_ascii_lowercase())
                    .or_default()
                    .insert(record.id.clone());
            }
        }
        self.changed.insert(record.id.clone());
        self.objects.insert(record.id.clone(), record);
    }

    fn mark(&self, unit_of_work: Option<&UnitOfWork>) -> StateMark {
        StateMark {
            next_append_index: self.next_append_index,
            next_transaction_sequence: self.next_transaction_sequence,
            flags: (
                self.fail_next_transaction_append,
                self.fail_next_transaction_stage,
                self.fail_next_transaction_commit,
            ),
            pending: unit_of_work.and_then(|uow| {
                self.pending_units
                    .get(uow)
                    .map(|pending| (uow.clone(), pending.clone()))
            }),
        }
    }

    fn undo(&mut self, mark: StateMark) {
        let appended = self
            .transaction_order
            .split_off(&AppendIndex::new(mark.next_append_index));
        for transaction_id in appended.values() {
            self.transactions.remove(transaction_id);
        }
        self.next_append_index = mark.next_append_index;
        self.next_transaction_sequence = mark.next_transaction_sequence;
        (
            self.fail_next_transaction_append,
            self.fail_next_transaction_stage,
            self.fail_next_transaction_commit,
        ) = mark.flags;
        if let Some((unit_of_work, pending)) = mark.pending {
            self.pending_units.insert(unit_of_work, pending);
        }
    }

    fn commit_shared_unit_of_work<C>(
        &mut self,
        unit_of_work: &UnitOfWork,
        cryptographic_provider: &mut C,
    ) -> TransactionEngineResult<()>
    where
        C: CryptographicProvider,
    {
        let pending = self.pending_units.remove(unit_of_work).ok_or_else(|| {
            transaction_storage_failure(format!("unit of work is not active: {unit_of_work}"))
        })?;

        if self.fail_next_transaction_commit {
            self.fail_next_transaction_commit = false;
            return Err(transaction_storage_failure(
                "injected transaction commit failure",
            ));
        }

        self.validate_object_replacements(&pending)?;

        for prepared in pending.transactions {
            self.finalize_and_insert(prepared, cryptographic_provider)?;
        }
        for (record, _) in pending.object_replacements {
            self.put(record);
        }

        Ok(())
    }

    fn validate_object_replacements(&self, pending: &PendingUnit) -> TransactionEngineResult<()> {
        for (record, expected_version) in &pending.object_replacements {
            let current = self.objects.get(&record.id).ok_or_else(|| {
                transaction_storage_failure(format!("object not found: {}", record.id))
            })?;
            if current.version != *expected_version {
                return Err(transaction_storage_failure(format!(
                    "object version conflict on {}: expected {}, actual {}",
                    record.id,
                    expected_version.value(),
                    current.version.value()
                )));
            }
        }
        Ok(())
    }

    fn transaction_identity_exists(
        &self,
        transaction_id: &open_eqms_transaction_engine::types::TransactionId,
    ) -> bool {
        self.transactions.contains_key(transaction_id)
            || self.pending_units.values().any(|pending| {
                pending
                    .transactions
                    .iter()
                    .any(|prepared| &prepared.id == transaction_id)
            })
    }

    fn finalize_and_insert<C>(
        &mut self,
        prepared: PreparedTransaction,
        cryptographic_provider: &mut C,
    ) -> TransactionEngineResult<TransactionRecord>
    where
        C: CryptographicProvider,
    {
        let mark = self.mark(None);
        let result = self.finalize_and_insert_inner(prepared, cryptographic_provider);
        if result.is_err() {
            self.undo(mark);
        }
        result
    }

    fn finalize_and_insert_inner<C>(
        &mut self,
        prepared: PreparedTransaction,
        cryptographic_provider: &mut C,
    ) -> TransactionEngineResult<TransactionRecord>
    where
        C: CryptographicProvider,
    {
        if self.transaction_identity_exists(&prepared.id) {
            return Err(TransactionEngineError::DuplicateIdentity {
                transaction_id: prepared.id,
            });
        }

        let append_index = AppendIndex::new(self.next_append_index);
        self.next_append_index += 1;
        let transaction_sequence = if prepared.level.requires_level2_fields() {
            let sequence = TransactionSequence::new(self.next_transaction_sequence);
            self.next_transaction_sequence += 1;
            Some(sequence)
        } else {
            None
        };

        // The Transaction Engine finalizes, so that this store hashes the same bytes as
        // every other (SPEC-003 Canonical Transaction Content).
        let record = finalize_prepared_transaction(
            prepared,
            append_index,
            transaction_sequence,
            cryptographic_provider,
        )?;

        self.transaction_order
            .insert(record.append_index, record.id.clone());
        self.transactions.insert(record.id.clone(), record.clone());
        Ok(record)
    }
}

impl ObjectStorageProvider for DemoObjectAndTransactionStore {
    fn get_type(
        &self,
        object_type: &ObjectTypeRef,
    ) -> ObjectRuntimeResult<Option<ObjectTypeDefinition>> {
        Ok(self.lock_object()?.object_types.get(object_type).cloned())
    }

    fn put_type(&mut self, definition: ObjectTypeDefinition) -> ObjectRuntimeResult<()> {
        self.lock_object()?
            .object_types
            .insert(definition.type_ref.clone(), definition);
        Ok(())
    }

    fn get_object(&self, object_id: &ObjectId) -> ObjectRuntimeResult<Option<ObjectRecord>> {
        Ok(self.lock_object()?.objects.get(object_id).cloned())
    }

    fn insert_object(&mut self, record: ObjectRecord) -> ObjectRuntimeResult<()> {
        let mut inner = self.lock_object()?;
        if inner.objects.contains_key(&record.id) {
            return Err(ObjectRuntimeError::DuplicateIdentity {
                object_id: record.id,
            });
        }
        inner.put(record);
        Ok(())
    }

    fn replace_object(
        &mut self,
        record: ObjectRecord,
        expected_version: Version,
    ) -> ObjectRuntimeResult<()> {
        let mut inner = self.lock_object()?;
        replace_committed_object(&mut inner, record, expected_version)
    }

    fn begin_unit_of_work(&mut self, unit_of_work: &UnitOfWork) -> ObjectRuntimeResult<()> {
        self.begin_shared_unit_of_work(unit_of_work)
            .map_err(object_storage_failure)
    }

    fn replace_object_in_unit_of_work(
        &mut self,
        unit_of_work: &UnitOfWork,
        record: ObjectRecord,
        expected_version: Version,
    ) -> ObjectRuntimeResult<()> {
        let mut inner = self.lock_object()?;
        let current =
            inner
                .objects
                .get(&record.id)
                .ok_or_else(|| ObjectRuntimeError::ObjectNotFound {
                    object_id: record.id.clone(),
                })?;
        if current.version != expected_version {
            return Err(ObjectRuntimeError::VersionConflict {
                object_id: record.id,
                expected: expected_version,
                actual: current.version,
            });
        }

        let pending = inner.pending_units.get_mut(unit_of_work).ok_or_else(|| {
            object_storage_failure(format!("unit of work is not active: {unit_of_work}"))
        })?;
        pending.object_replacements.push((record, expected_version));
        Ok(())
    }

    fn commit_unit_of_work(&mut self, unit_of_work: &UnitOfWork) -> ObjectRuntimeResult<()> {
        let mut inner = self.lock_object()?;
        let pending = inner
            .pending_units
            .get(unit_of_work)
            .cloned()
            .ok_or_else(|| {
                object_storage_failure(format!("unit of work is not active: {unit_of_work}"))
            })?;
        if !pending.transactions.is_empty() {
            return Err(object_storage_failure(
                "shared transaction staging requires commit_shared_unit_of_work",
            ));
        }
        for (record, expected_version) in pending.object_replacements {
            replace_committed_object(&mut inner, record, expected_version)?;
        }
        inner.pending_units.remove(unit_of_work);
        Ok(())
    }

    fn rollback_unit_of_work(&mut self, unit_of_work: &UnitOfWork) -> ObjectRuntimeResult<()> {
        self.rollback_shared_unit_of_work(unit_of_work)
            .map_err(object_storage_failure)
    }

    fn object_exists(&self, object_id: &ObjectId) -> ObjectRuntimeResult<bool> {
        Ok(self.lock_object()?.objects.contains_key(object_id))
    }

    fn visit_objects(
        &self,
        visitor: &mut dyn FnMut(&ObjectRecord) -> ObjectRuntimeResult<()>,
    ) -> ObjectRuntimeResult<()> {
        for record in self.lock_object()?.objects.values() {
            visitor(record)?;
        }
        Ok(())
    }
}

impl TransactionStore for DemoObjectAndTransactionStore {
    fn transaction_exists(
        &self,
        transaction_id: &open_eqms_transaction_engine::types::TransactionId,
    ) -> TransactionEngineResult<bool> {
        Ok(self
            .lock_transaction()?
            .transaction_identity_exists(transaction_id))
    }

    fn get_transaction(
        &self,
        transaction_id: &open_eqms_transaction_engine::types::TransactionId,
    ) -> TransactionEngineResult<Option<TransactionRecord>> {
        Ok(self
            .lock_transaction()?
            .transactions
            .get(transaction_id)
            .cloned())
    }

    fn append_transaction<C>(
        &mut self,
        prepared: PreparedTransaction,
        cryptographic_provider: &mut C,
    ) -> TransactionEngineResult<TransactionRecord>
    where
        C: CryptographicProvider,
    {
        let mut inner = self.lock_transaction()?;
        if inner.fail_next_transaction_append {
            inner.fail_next_transaction_append = false;
            return Err(transaction_storage_failure(
                "injected transaction append failure",
            ));
        }
        inner.finalize_and_insert(prepared, cryptographic_provider)
    }

    fn stage_transaction(
        &mut self,
        unit_of_work: &UnitOfWork,
        prepared: PreparedTransaction,
    ) -> TransactionEngineResult<()> {
        let mut inner = self.lock_transaction()?;
        if inner.fail_next_transaction_stage {
            inner.fail_next_transaction_stage = false;
            return Err(transaction_storage_failure(
                "injected transaction stage failure",
            ));
        }
        if inner.transaction_identity_exists(&prepared.id) {
            return Err(TransactionEngineError::DuplicateIdentity {
                transaction_id: prepared.id,
            });
        }
        let pending = inner.pending_units.get_mut(unit_of_work).ok_or_else(|| {
            transaction_storage_failure(format!("unit of work is not active: {unit_of_work}"))
        })?;
        pending.transactions.push(prepared);
        Ok(())
    }

    fn read_append_index_range(
        &self,
        start: AppendIndex,
        max: usize,
    ) -> TransactionEngineResult<Vec<TransactionRecord>> {
        let inner = self.lock_transaction()?;
        Ok(inner
            .transaction_order
            .range(start..)
            .take(max)
            .filter_map(|(_, transaction_id)| inner.transactions.get(transaction_id))
            .cloned()
            .collect())
    }
}

impl SharedTransitionStore for DemoObjectAndTransactionStore {
    fn begin_shared_transition(&self, unit_of_work: &UnitOfWork) -> ProcessEngineResult<()> {
        self.begin_shared_unit_of_work(unit_of_work)
            .map_err(|message| ProcessEngineError::UnitOfWorkBeginFailure { message })
    }

    fn commit_shared_transition<C>(
        &self,
        unit_of_work: &UnitOfWork,
        cryptographic_provider: &mut C,
    ) -> ProcessEngineResult<()>
    where
        C: CryptographicProvider,
    {
        self.commit_shared_unit_of_work(unit_of_work, cryptographic_provider)
            .map_err(|error| ProcessEngineError::UnitOfWorkCommitFailure {
                message: error.to_string(),
            })
    }

    fn rollback_shared_transition(&self, unit_of_work: &UnitOfWork) -> ProcessEngineResult<()> {
        self.rollback_shared_unit_of_work(unit_of_work)
            .map_err(|message| ProcessEngineError::UnitOfWorkFailure { message })
    }
}

#[derive(Clone, Default)]
pub struct DemoEventStore {
    inner: Arc<Mutex<DemoEventState>>,
}

#[derive(Clone, Default)]
struct DemoEventState {
    types: BTreeMap<EventTypeRef, EventTypeDefinition>,
    events: BTreeMap<EventId, EventRecord>,
    sequence_order: BTreeMap<AppendSequence, EventId>,
    fail_next_append: bool,
}

impl DemoEventStore {
    pub fn fail_next_append(&self) {
        self.inner
            .lock()
            .expect("demo event store lock poisoned")
            .fail_next_append = true;
    }

    pub fn event_count(&self) -> usize {
        self.inner
            .lock()
            .expect("demo event store lock poisoned")
            .events
            .len()
    }

    /// The highest Append Sequence, 0 when there is no Event.
    pub fn last_sequence(&self) -> u64 {
        let inner = self.inner.lock().expect("demo event store lock poisoned");
        inner
            .sequence_order
            .keys()
            .next_back()
            .map_or(0, |last| last.value())
    }

    /// Puts the kept form of an Event in place of the one computed again (ADR-0015).
    pub fn take_kept(&self, record: EventRecord) {
        let mut inner = self.inner.lock().expect("demo event store lock poisoned");
        if let Some(held) = inner.events.get_mut(&record.id) {
            *held = record;
        }
    }

    /// The registered Event Types, for a copy of the whole state.
    pub fn event_type_definitions(&self) -> Vec<EventTypeDefinition> {
        let inner = self.inner.lock().expect("demo event store lock poisoned");
        inner.types.values().cloned().collect()
    }

    fn lock_event(&self) -> EventEngineResult<MutexGuard<'_, DemoEventState>> {
        self.inner
            .lock()
            .map_err(|_| event_storage_failure("demo event store lock poisoned"))
    }
}

impl EventStorageProvider for DemoEventStore {
    fn get_type(
        &self,
        event_type: &EventTypeRef,
    ) -> EventEngineResult<Option<EventTypeDefinition>> {
        Ok(self.lock_event()?.types.get(event_type).cloned())
    }

    fn insert_type(&mut self, definition: EventTypeDefinition) -> EventEngineResult<()> {
        let mut inner = self.lock_event()?;
        if inner.types.contains_key(&definition.type_ref) {
            return Err(EventEngineError::MalformedMetadata {
                failure: MetadataError::EventTypeAlreadyRegistered {
                    event_type: definition.type_ref,
                },
            });
        }
        inner.types.insert(definition.type_ref.clone(), definition);
        Ok(())
    }

    fn get_event(&self, event_id: &EventId) -> EventEngineResult<Option<EventRecord>> {
        Ok(self.lock_event()?.events.get(event_id).cloned())
    }

    fn event_exists(&self, event_id: &EventId) -> EventEngineResult<bool> {
        Ok(self.lock_event()?.events.contains_key(event_id))
    }

    fn append_event(&mut self, record: EventRecord) -> EventEngineResult<()> {
        let mut inner = self.lock_event()?;
        if inner.fail_next_append {
            inner.fail_next_append = false;
            return Err(event_storage_failure("injected event append failure"));
        }
        if inner.events.contains_key(&record.id) {
            return Err(EventEngineError::DuplicateIdentity {
                event_id: record.id,
            });
        }
        if inner.sequence_order.contains_key(&record.append_sequence) {
            return Err(EventEngineError::AppendSequenceConflict {
                append_sequence: record.append_sequence,
            });
        }

        inner
            .sequence_order
            .insert(record.append_sequence, record.id.clone());
        inner.events.insert(record.id.clone(), record);
        Ok(())
    }

    fn read_sequence_range(
        &self,
        start: AppendSequence,
        max: usize,
    ) -> EventEngineResult<Vec<EventRecord>> {
        let inner = self.lock_event()?;
        Ok(inner
            .sequence_order
            .range(start..)
            .take(max)
            .filter_map(|(_, event_id)| inner.events.get(event_id))
            .cloned()
            .collect())
    }
}

fn replace_committed_object(
    inner: &mut DemoObjectAndTransactionState,
    record: ObjectRecord,
    expected_version: Version,
) -> ObjectRuntimeResult<()> {
    let current =
        inner
            .objects
            .get(&record.id)
            .ok_or_else(|| ObjectRuntimeError::ObjectNotFound {
                object_id: record.id.clone(),
            })?;
    if current.version != expected_version {
        return Err(ObjectRuntimeError::VersionConflict {
            object_id: record.id,
            expected: expected_version,
            actual: current.version,
        });
    }

    inner.put(record);
    Ok(())
}

fn said(error: impl ToString) -> String {
    error.to_string()
}

/// Reads back everything a database holds through the engines' storage traits, for the
/// types named in `like`, and says what differs from it.
fn differences(store: &SqliteStore, like: &Snapshot) -> Result<Option<&'static str>, String> {
    for definition in &like.object_types {
        let found = ObjectStorageProvider::get_type(store, &definition.type_ref).map_err(said)?;
        if found.as_ref() != Some(definition) {
            return Ok(Some("an Object Type"));
        }
    }
    for definition in &like.event_types {
        let found =
            open_eqms_event_engine::storage::StorageProvider::get_type(store, &definition.type_ref)
                .map_err(said)?;
        if found.as_ref() != Some(definition) {
            return Ok(Some("an Event Type"));
        }
    }
    let mut objects = Vec::new();
    store
        .visit_objects(&mut |record| {
            objects.push(record.clone());
            Ok(())
        })
        .map_err(said)?;
    if objects != like.objects {
        return Ok(Some("the Objects"));
    }
    let events = store
        .read_sequence_range(AppendSequence::first(), usize::MAX)
        .map_err(said)?;
    if events != like.events {
        return Ok(Some("the Events"));
    }
    let transactions = store
        .read_append_index_range(AppendIndex::first(), usize::MAX)
        .map_err(said)?;
    if transactions != like.transactions {
        return Ok(Some("the Transactions"));
    }
    Ok(None)
}

/// Writes what the two stores hold into a new database file (SPEC-009), reads it back and
/// compares. A file that is there is left alone; one that does not come out right is
/// removed. Returns the numbers of Objects, Events and Transactions written.
pub fn write_database(
    objects_and_transactions: &DemoObjectAndTransactionStore,
    events: &DemoEventStore,
    path: &str,
) -> Result<(usize, usize, usize), String> {
    if Path::new(path).exists() {
        return Err(format!(
            "{path} is there already; name a file that does not exist"
        ));
    }
    let mut objects = Vec::new();
    objects_and_transactions
        .visit_objects(&mut |record| {
            objects.push(record.clone());
            Ok(())
        })
        .map_err(said)?;
    let snapshot = Snapshot {
        object_types: objects_and_transactions.object_type_definitions(),
        objects,
        event_types: events.event_type_definitions(),
        events: events
            .read_sequence_range(AppendSequence::first(), usize::MAX)
            .map_err(said)?,
        transactions: objects_and_transactions
            .read_append_index_range(AppendIndex::first(), usize::MAX)
            .map_err(said)?,
    };
    let written = (|| {
        let store = SqliteStore::open(path, "").map_err(said)?;
        store.load(&snapshot).map_err(said)?;
        drop(store);
        let again = SqliteStore::open(path, "").map_err(said)?;
        match differences(&again, &snapshot)? {
            Some(what) => Err(format!("{what} did not come back as written")),
            None => Ok(()),
        }
    })();
    if let Err(error) = written {
        // The file was made by this call, a moment ago.
        let _ = std::fs::remove_file(path);
        return Err(format!("cannot write {path}: {error}"));
    }
    Ok((
        snapshot.objects.len(),
        snapshot.events.len(),
        snapshot.transactions.len(),
    ))
}

/// The Business Events and Transactions numbered after the two given numbers.
pub fn facts_after(
    objects_and_transactions: &DemoObjectAndTransactionStore,
    events: &DemoEventStore,
    after: (u64, u64),
) -> Result<Snapshot, String> {
    Ok(Snapshot {
        event_types: events.event_type_definitions(),
        events: events
            .read_sequence_range(AppendSequence::new(after.0 + 1), usize::MAX)
            .map_err(said)?,
        transactions: objects_and_transactions
            .read_append_index_range(AppendIndex::new(after.1 + 1), usize::MAX)
            .map_err(said)?,
        ..Snapshot::default()
    })
}

/// The same from the database.
pub fn kept_after(store: &SqliteStore, after: (u64, u64)) -> Result<Snapshot, String> {
    Ok(Snapshot {
        events: EventStorageProvider::read_sequence_range(
            store,
            AppendSequence::new(after.0 + 1),
            i64::MAX as usize,
        )
        .map_err(said)?,
        transactions: TransactionStore::read_append_index_range(
            store,
            AppendIndex::new(after.1 + 1),
            i64::MAX as usize,
        )
        .map_err(said)?,
        ..Snapshot::default()
    })
}

fn object_storage_failure(message: impl Into<String>) -> ObjectRuntimeError {
    ObjectRuntimeError::StorageProviderFailure {
        message: message.into(),
    }
}

fn transaction_storage_failure(message: impl Into<String>) -> TransactionEngineError {
    TransactionEngineError::StorageProviderFailure {
        message: message.into(),
    }
}

fn event_storage_failure(message: impl Into<String>) -> EventEngineError {
    EventEngineError::StorageProviderFailure {
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use open_eqms_object_runtime::types::{LifecycleState, OwnershipInfo, PermissionScopeRef};

    fn record(id: &str, name: &str) -> ObjectRecord {
        ObjectRecord {
            id: ObjectId::new(id),
            object_type: ObjectTypeRef::new("thing", 1),
            properties: BTreeMap::from([(
                "name".to_owned(),
                PropertyValue::Text {
                    value: name.to_owned(),
                    language: None,
                },
            )]),
            relations: BTreeSet::new(),
            lifecycle_state: LifecycleState::new("active"),
            ownership: OwnershipInfo::new(ObjectId::new("someone"), BTreeSet::new()),
            permission_scope: PermissionScopeRef::new("here"),
            version: Version::initial(),
            retention_rule: None,
            external_references: BTreeSet::new(),
            comments_ref: None,
            attachments_ref: None,
        }
    }

    #[test]
    fn who_holds_a_name_follows_every_write() {
        let mut store = DemoObjectAndTransactionStore::default();
        let thing = ObjectTypeRef::new("thing", 1);
        let holders = |store: &DemoObjectAndTransactionStore, name: &str| {
            store
                .with_text(&thing, "name", name)
                .iter()
                .map(|r| r.id.as_str().to_owned())
                .collect::<Vec<_>>()
        };
        store.insert_object(record("a-1", "Press")).unwrap();
        assert_eq!(holders(&store, "press"), ["a-1"]);
        // Written after the index was made, and replaced with another name.
        store.insert_object(record("a-2", "PRESS")).unwrap();
        assert_eq!(holders(&store, "Press"), ["a-1", "a-2"]);
        store
            .replace_object(record("a-1", "Lathe"), Version::initial())
            .unwrap();
        assert_eq!(holders(&store, "press"), ["a-2"]);
        assert_eq!(holders(&store, "lathe"), ["a-1"]);
        assert!(holders(&store, "mill").is_empty());
        let changed = store.take_changed();
        assert_eq!(changed.len(), 2);
        assert!(store.take_changed().is_empty());
    }
}
