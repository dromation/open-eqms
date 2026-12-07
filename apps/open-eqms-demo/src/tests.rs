use crate::asset_model::{
    asset_calibration_accepted_event_type_ref, asset_calibration_performed_event_type_ref,
    asset_event_type_definitions, asset_object_type_definition, asset_object_type_ref,
    asset_registered_event_type_ref, register_event_metadata, register_object_metadata,
    ASSET_CALIBRATION_ACCEPTED_EVENT_TYPE_NAME, ASSET_CALIBRATION_PERFORMED_EVENT_TYPE_NAME,
    ASSET_OBJECT_TYPE_NAME, ASSET_REGISTERED_EVENT_TYPE_NAME,
};
use crate::authorization::{demo_query_security_engine, demo_query_security_engine_for_records};
use crate::clock::DeterministicClock;
use crate::crypto::DemoCryptographicProvider;
use crate::event_query_adapter::EventEngineQuerySource;
use crate::ids::{
    DeterministicAppendSequences, DeterministicEventIds, DeterministicObjectIds,
    DeterministicTransactionIds,
};
use crate::outcome::{ConsistencyStatus, StepId};
use crate::query_adapter::ObjectRuntimeQuerySource;
use crate::scenario::{DemoApp, RecordCalibrationInput, RegisterAssetInput};
use crate::storage::{DemoEventStore, DemoObjectAndTransactionStore};
use crate::{cli, journal, session};
use open_eqms_event_engine::errors::{
    EventEngineError, EventEngineResult, MetadataError as EventMetadataError,
};
use open_eqms_event_engine::storage::StorageProvider as EventStorageProvider;
use open_eqms_event_engine::storage::{AppendSequenceGenerator, EventIdGenerator};
use open_eqms_event_engine::types::{
    AppendSequence, EventId, EventRecord, EventTypeDefinition, EventTypeRef,
};
use open_eqms_event_engine::EventEngine;
use open_eqms_object_runtime::errors::{
    MetadataError as ObjectMetadataError, ObjectRuntimeError, ObjectRuntimeResult,
};
use open_eqms_object_runtime::storage::ObjectIdGenerator;
use open_eqms_object_runtime::storage::StorageProvider as ObjectStorageProvider;
use open_eqms_object_runtime::types::{
    LifecycleState, ObjectRecord, ObjectTypeDefinition, ObjectTypeRef, OwnershipInfo,
    PermissionScopeRef, PropertyChange, Version,
};
use open_eqms_object_runtime::{CreateObjectRequest, ObjectChanges, ObjectRuntime};
use open_eqms_query_engine::{
    CallerPermissionContext as QueryCallerPermissionContext, Pagination, PartialResultPolicy,
    Predicate, PresentationType, QueryDefinition, QueryEngine, QueryExecutionRequest,
    QueryResultId, QuerySourceRef, TemporalScope,
};
use open_eqms_runtime_contracts::{ObjectId, PropertyValue, UnitOfWork};
use open_eqms_transaction_engine::crypto::CryptographicProvider;
use open_eqms_transaction_engine::storage::TransactionIdGenerator;
use open_eqms_transaction_engine::types::{
    ActorRef, DeviceRef, OperationDescriptor, PriorReference, SiteRef, TransactionId,
    TransactionLevel, TransactionSchemaVersion, TransactionTimestamp,
};
use open_eqms_transaction_engine::{
    AppendTransactionRequest, AppendTransactionResult, TransactionEngine,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct ObjectMetadataStore {
    types: BTreeMap<ObjectTypeRef, ObjectTypeDefinition>,
}

impl ObjectStorageProvider for ObjectMetadataStore {
    fn get_type(
        &self,
        object_type: &ObjectTypeRef,
    ) -> ObjectRuntimeResult<Option<ObjectTypeDefinition>> {
        Ok(self.types.get(object_type).cloned())
    }

    fn put_type(&mut self, definition: ObjectTypeDefinition) -> ObjectRuntimeResult<()> {
        self.types.insert(definition.type_ref.clone(), definition);
        Ok(())
    }

    fn get_object(&self, _object_id: &ObjectId) -> ObjectRuntimeResult<Option<ObjectRecord>> {
        Ok(None)
    }

    fn insert_object(&mut self, _record: ObjectRecord) -> ObjectRuntimeResult<()> {
        Ok(())
    }

    fn replace_object(
        &mut self,
        _record: ObjectRecord,
        _expected_version: Version,
    ) -> ObjectRuntimeResult<()> {
        Ok(())
    }

    fn object_exists(&self, _object_id: &ObjectId) -> ObjectRuntimeResult<bool> {
        Ok(false)
    }

    fn visit_objects(
        &self,
        _visitor: &mut dyn FnMut(&ObjectRecord) -> ObjectRuntimeResult<()>,
    ) -> ObjectRuntimeResult<()> {
        Ok(())
    }
}

#[derive(Default)]
struct EventMetadataStore {
    types: BTreeMap<EventTypeRef, EventTypeDefinition>,
}

impl EventStorageProvider for EventMetadataStore {
    fn get_type(
        &self,
        event_type: &EventTypeRef,
    ) -> EventEngineResult<Option<EventTypeDefinition>> {
        Ok(self.types.get(event_type).cloned())
    }

    fn insert_type(&mut self, definition: EventTypeDefinition) -> EventEngineResult<()> {
        self.types.insert(definition.type_ref.clone(), definition);
        Ok(())
    }

    fn get_event(&self, _event_id: &EventId) -> EventEngineResult<Option<EventRecord>> {
        Ok(None)
    }

    fn event_exists(&self, _event_id: &EventId) -> EventEngineResult<bool> {
        Ok(false)
    }

    fn append_event(&mut self, _record: EventRecord) -> EventEngineResult<()> {
        Ok(())
    }

    fn read_sequence_range(
        &self,
        _start: AppendSequence,
        _max: usize,
    ) -> EventEngineResult<Vec<EventRecord>> {
        Ok(Vec::new())
    }
}

fn test_asset_create_request() -> CreateObjectRequest {
    CreateObjectRequest {
        object_type: asset_object_type_ref(),
        properties: BTreeMap::from([
            text_property("identity_label", "Scale A-100"),
            enum_property("asset_class", "measuring_equipment"),
            text_property("organization", "Open-EQMS Demo"),
            text_property("location", "Calibration Lab"),
            text_property("manufacturer", "Demo Instruments"),
            text_property("model", "DI-100"),
            text_property("serial_number", "SN-100"),
            enum_property("status", "registered"),
            text_property("responsible_reference", "demo-operator"),
            datetime_property("registered_at", "2026-07-15T10:00:00Z"),
            (
                "calibration_required".to_owned(),
                PropertyValue::Boolean(true),
            ),
            (
                "calibration_interval_days".to_owned(),
                PropertyValue::Number(365.0),
            ),
            datetime_property("next_calibration_due", "2027-07-15T10:00:00Z"),
        ]),
        relations: BTreeSet::new(),
        lifecycle_state: LifecycleState::new("active"),
        ownership: OwnershipInfo::new(ObjectId::new("demo-operator"), BTreeSet::new()),
        permission_scope: PermissionScopeRef::new("demo-local-scope"),
        retention_rule: None,
        external_references: BTreeSet::new(),
        comments_ref: None,
        attachments_ref: None,
    }
}

fn calibration_acceptance_changes() -> ObjectChanges {
    let mut changes = ObjectChanges::default();
    changes.property_changes.insert(
        "status".to_owned(),
        PropertyChange::Set(PropertyValue::EnumValue("in_service".to_owned())),
    );
    changes.property_changes.insert(
        "next_calibration_due".to_owned(),
        PropertyChange::Set(PropertyValue::DateTime("2027-07-15T10:00:00Z".to_owned())),
    );
    changes
}

fn level2_calibration_transaction(
    asset_id: ObjectId,
    registration_transaction_id: TransactionId,
    base_version: Version,
    resulting_version: Version,
) -> AppendTransactionRequest {
    AppendTransactionRequest {
        schema_version: TransactionSchemaVersion::new(1),
        level: TransactionLevel::Level2,
        object_id: asset_id,
        operation: OperationDescriptor::new("asset.calibration.accepted"),
        old_value: PropertyValue::Text {
            value: "status=registered,next_calibration_due=2027-07-15T10:00:00Z".to_owned(),
            language: Some("en".to_owned()),
        },
        new_value: PropertyValue::Text {
            value: "status=in_service,next_calibration_due=2027-07-15T10:00:00Z".to_owned(),
            language: Some("en".to_owned()),
        },
        actor: ActorRef::new("demo-operator"),
        device: DeviceRef::new("demo-cli"),
        site: Some(SiteRef::new("demo-site")),
        edit_timestamp: TransactionTimestamp::new("2026-07-15T10:00:04Z"),
        base_version,
        resulting_version,
        server_receipt_time: Some(TransactionTimestamp::new("2026-07-15T10:00:05Z")),
        prior_reference: Some(PriorReference::Transaction(registration_transaction_id)),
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

fn text_property(name: &str, value: &str) -> (String, PropertyValue) {
    (
        name.to_owned(),
        PropertyValue::Text {
            value: value.to_owned(),
            language: Some("en".to_owned()),
        },
    )
}

fn enum_property(name: &str, value: &str) -> (String, PropertyValue) {
    (name.to_owned(), PropertyValue::EnumValue(value.to_owned()))
}

fn datetime_property(name: &str, value: &str) -> (String, PropertyValue) {
    (name.to_owned(), PropertyValue::DateTime(value.to_owned()))
}

fn text_property_value(record: &ObjectRecord, name: &str) -> String {
    match record.properties.get(name).unwrap() {
        PropertyValue::Text { value, .. }
        | PropertyValue::DateTime(value)
        | PropertyValue::EnumValue(value) => value.clone(),
        value => panic!("unexpected property kind for {name}: {value:?}"),
    }
}

fn register_demo_asset(app: &mut DemoApp) -> (ObjectId, TransactionId) {
    let registration = app.register_asset(RegisterAssetInput::demo());
    assert_eq!(registration.consistency_status, ConsistencyStatus::Complete);
    (
        registration.created_object_id.unwrap(),
        registration.created_transaction_ids[0].clone(),
    )
}

#[test]
fn deterministic_generators_replay_identical_sequences() {
    fn scenario() -> Vec<String> {
        let mut object_ids = DeterministicObjectIds::new("asset");
        let mut event_ids = DeterministicEventIds::new("event");
        let mut transaction_ids = DeterministicTransactionIds::new("txn");
        let mut append_sequences = DeterministicAppendSequences::new();

        vec![
            object_ids.next_id().to_string(),
            object_ids.next_id().to_string(),
            event_ids.next_id().to_string(),
            event_ids.next_id().to_string(),
            transaction_ids.next_id().to_string(),
            transaction_ids.next_id().to_string(),
            append_sequences.next_sequence().value().to_string(),
            append_sequences.next_sequence().value().to_string(),
        ]
    }

    assert_eq!(scenario(), scenario());
}

#[test]
fn deterministic_clock_replays_fixed_timestamps() {
    fn scenario() -> Vec<String> {
        let mut clock = DeterministicClock::new(&["2026-07-15T10:00:00Z", "2026-07-15T10:00:01Z"]);

        vec![
            clock.next_timestamp(),
            clock.next_event_timestamp().as_str().to_owned(),
            clock.next_transaction_timestamp().as_str().to_owned(),
        ]
    }

    assert_eq!(scenario(), scenario());
    assert_eq!(
        scenario(),
        vec![
            "2026-07-15T10:00:00Z".to_owned(),
            "2026-07-15T10:00:01Z".to_owned(),
            "2026-07-15T10:00:00Z".to_owned()
        ]
    );
}

#[test]
fn demo_crypto_hash_is_deterministic_and_demo_only() {
    let mut first = DemoCryptographicProvider::default();
    let mut second = DemoCryptographicProvider::default();

    let first_hash = first.hash(b"same canonical content").unwrap();
    let second_hash = second.hash(b"same canonical content").unwrap();

    assert_eq!(first_hash, second_hash);
    assert!(first_hash.as_str().starts_with("demo-noncrypto-"));
}

#[test]
fn asset_and_event_metadata_registration_succeeds() {
    let object_runtime = ObjectRuntime::new(
        ObjectMetadataStore::default(),
        DeterministicObjectIds::new("asset"),
    );
    let event_engine = EventEngine::new(
        EventMetadataStore::default(),
        DeterministicEventIds::new("event"),
        DeterministicAppendSequences::new(),
    );

    register_object_metadata(&object_runtime).unwrap();
    register_event_metadata(&event_engine).unwrap();

    let object_type = object_runtime
        .get_object_type(&asset_object_type_ref())
        .unwrap();
    assert_eq!(object_type.type_ref.name, ASSET_OBJECT_TYPE_NAME);
    assert_eq!(object_type.properties.len(), 16);

    let event_types = [
        event_engine
            .get_event_type(&asset_registered_event_type_ref())
            .unwrap(),
        event_engine
            .get_event_type(&asset_event_type_definitions()[1].type_ref)
            .unwrap(),
        event_engine
            .get_event_type(&asset_event_type_definitions()[2].type_ref)
            .unwrap(),
    ];
    let event_names = event_types
        .iter()
        .map(|definition| definition.type_ref.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        event_names,
        [
            ASSET_REGISTERED_EVENT_TYPE_NAME,
            ASSET_CALIBRATION_PERFORMED_EVENT_TYPE_NAME,
            ASSET_CALIBRATION_ACCEPTED_EVENT_TYPE_NAME
        ]
    );
}

#[test]
fn malformed_asset_metadata_is_rejected_by_engine_validators() {
    let object_runtime = ObjectRuntime::new(
        ObjectMetadataStore::default(),
        DeterministicObjectIds::new("asset"),
    );
    let mut malformed_object = asset_object_type_definition();
    let definition = malformed_object
        .properties
        .remove("identity_label")
        .unwrap();
    malformed_object
        .properties
        .insert("wrong_key".to_owned(), definition);

    let object_error = object_runtime
        .register_object_type(malformed_object)
        .unwrap_err();
    assert!(matches!(
        object_error,
        ObjectRuntimeError::MalformedMetadata {
            failure: ObjectMetadataError::PropertyKeyMismatch { .. }
        }
    ));

    let event_engine = EventEngine::new(
        EventMetadataStore::default(),
        DeterministicEventIds::new("event"),
        DeterministicAppendSequences::new(),
    );
    let mut malformed_event = asset_event_type_definitions().remove(0);
    malformed_event.type_ref = EventTypeRef::new("", 1);

    let event_error = event_engine
        .register_event_type(malformed_event)
        .unwrap_err();
    assert!(matches!(
        event_error,
        EventEngineError::MalformedMetadata {
            failure: EventMetadataError::EmptyTypeName
        }
    ));
}

#[test]
fn combined_store_commits_object_update_and_level2_transaction_together() {
    let store = DemoObjectAndTransactionStore::default();
    let object_runtime = ObjectRuntime::new(store.clone(), DeterministicObjectIds::new("asset"));
    let transaction_engine = TransactionEngine::new(
        store.clone(),
        DeterministicTransactionIds::new("txn"),
        DemoCryptographicProvider::default(),
    );
    register_object_metadata(&object_runtime).unwrap();
    let created = object_runtime
        .create_object(test_asset_create_request())
        .unwrap();
    let registration_transaction_id = TransactionId::new("txn-registration");
    let unit_of_work = UnitOfWork::new("uow-calibration-commit");

    store.begin_shared_unit_of_work(&unit_of_work).unwrap();
    let updated = object_runtime
        .update_object_in_unit_of_work(
            open_eqms_object_runtime::UpdateObjectRequest {
                object_id: created.object_id.clone(),
                base_version: created.version,
                changes: calibration_acceptance_changes(),
            },
            &unit_of_work,
        )
        .unwrap();
    let staged_transaction = match transaction_engine
        .append_transaction_in_unit_of_work(
            level2_calibration_transaction(
                created.object_id.clone(),
                registration_transaction_id.clone(),
                created.version,
                updated.version,
            ),
            &unit_of_work,
        )
        .unwrap()
    {
        AppendTransactionResult::Staged(staged) => staged,
        AppendTransactionResult::Committed(_) => panic!("expected staged transaction append"),
    };

    let before_commit = object_runtime.read_object(&created.object_id).unwrap();
    assert_eq!(before_commit.version, Version::initial());
    assert_eq!(text_property_value(&before_commit, "status"), "registered");

    store
        .commit_shared_unit_of_work(&unit_of_work, &mut DemoCryptographicProvider::default())
        .unwrap();

    let after_commit = object_runtime.read_object(&created.object_id).unwrap();
    assert_eq!(after_commit.version, Version::new(2));
    assert_eq!(text_property_value(&after_commit, "status"), "in_service");

    let transaction = transaction_engine
        .read_transaction(&staged_transaction.transaction_id)
        .unwrap();
    assert_eq!(transaction.level, TransactionLevel::Level2);
    assert_eq!(
        transaction.prior_reference,
        Some(PriorReference::Transaction(registration_transaction_id))
    );
    assert_eq!(transaction.prior_transaction_hash, None);
    assert!(transaction.transaction_hash.is_some());
}

#[test]
fn transaction_commit_failure_rolls_back_paired_object_update() {
    let store = DemoObjectAndTransactionStore::default();
    let object_runtime = ObjectRuntime::new(store.clone(), DeterministicObjectIds::new("asset"));
    let transaction_engine = TransactionEngine::new(
        store.clone(),
        DeterministicTransactionIds::new("txn"),
        DemoCryptographicProvider::default(),
    );
    register_object_metadata(&object_runtime).unwrap();
    let created = object_runtime
        .create_object(test_asset_create_request())
        .unwrap();
    let unit_of_work = UnitOfWork::new("uow-calibration-fails");

    store.begin_shared_unit_of_work(&unit_of_work).unwrap();
    let updated = object_runtime
        .update_object_in_unit_of_work(
            open_eqms_object_runtime::UpdateObjectRequest {
                object_id: created.object_id.clone(),
                base_version: created.version,
                changes: calibration_acceptance_changes(),
            },
            &unit_of_work,
        )
        .unwrap();
    let staged_transaction = match transaction_engine
        .append_transaction_in_unit_of_work(
            level2_calibration_transaction(
                created.object_id.clone(),
                TransactionId::new("txn-registration"),
                created.version,
                updated.version,
            ),
            &unit_of_work,
        )
        .unwrap()
    {
        AppendTransactionResult::Staged(staged) => staged,
        AppendTransactionResult::Committed(_) => panic!("expected staged transaction append"),
    };
    store.fail_next_transaction_commit();

    assert!(store
        .commit_shared_unit_of_work(&unit_of_work, &mut DemoCryptographicProvider::default())
        .is_err());

    let after_failure = object_runtime.read_object(&created.object_id).unwrap();
    assert_eq!(after_failure.version, Version::initial());
    assert_eq!(text_property_value(&after_failure, "status"), "registered");
    assert!(transaction_engine
        .read_transaction(&staged_transaction.transaction_id)
        .is_err());
    assert_eq!(store.transaction_count(), 0);
}

#[test]
fn independent_event_store_has_no_unit_of_work_trait_surface() {
    fn accepts_event_storage_provider<S: EventStorageProvider>(_store: S) {}

    accepts_event_storage_provider(DemoEventStore::default());

    let source = include_str!("storage.rs");
    let event_store_source = source
        .split("pub struct DemoEventStore")
        .nth(1)
        .expect("DemoEventStore source section");
    assert!(!event_store_source.contains("UnitOfWork"));
    assert!(!event_store_source.contains("stage_event"));
    assert!(!event_store_source.contains("commit_unit_of_work"));
    assert!(!event_store_source.contains("rollback_unit_of_work"));
}

#[test]
fn register_asset_command_creates_readable_object_event_and_level1_transaction() {
    let mut app = DemoApp::new();

    let outcome = app.register_asset(RegisterAssetInput::demo());

    assert_eq!(outcome.consistency_status, ConsistencyStatus::Complete);
    assert!(outcome.is_complete());
    assert_eq!(outcome.failed_step, None);
    let object_id = outcome.created_object_id.clone().unwrap();
    assert_eq!(object_id.as_str(), "asset-0001");

    let asset = app.read_asset(&object_id).unwrap();
    assert_eq!(asset.id, object_id);
    assert_eq!(asset.version, Version::initial());
    assert_eq!(text_property_value(&asset, "identity_label"), "Scale A-100");

    assert_eq!(outcome.created_event_ids.len(), 1);
    let event = app.read_event(&outcome.created_event_ids[0]).unwrap();
    assert_eq!(event.event_type, asset_registered_event_type_ref());
    assert!(event.object_refs.contains(&asset.id));

    assert_eq!(outcome.created_transaction_ids.len(), 1);
    let transaction = app
        .read_transaction(&outcome.created_transaction_ids[0])
        .unwrap();
    assert_eq!(transaction.level, TransactionLevel::Level1);
    assert_eq!(transaction.object_id, asset.id);
    assert_eq!(transaction.prior_reference, None);
    assert_eq!(transaction.prior_transaction_hash, None);
    assert_eq!(transaction.transaction_hash, None);
}

#[test]
fn invalid_register_asset_input_is_rejected_before_object_runtime_call() {
    let mut app = DemoApp::new();
    let mut input = RegisterAssetInput::demo();
    input.identity_label.clear();

    let outcome = app.register_asset(input);

    assert_eq!(
        outcome.consistency_status,
        ConsistencyStatus::FailedBeforeMutation
    );
    assert_eq!(outcome.failed_step, Some(StepId::ValidateAssetInput));
    assert_eq!(outcome.created_object_id, None);
    assert!(outcome.created_event_ids.is_empty());
    assert!(outcome.created_transaction_ids.is_empty());
    assert_eq!(app.object_count(), 0);
    assert_eq!(app.event_count(), 0);
    assert_eq!(app.transaction_count(), 0);
}

#[test]
fn registration_transaction_failure_returns_partial_outcome_with_existing_records() {
    let mut app = DemoApp::new();
    app.fail_next_registration_transaction_append();

    let outcome = app.register_asset(RegisterAssetInput::demo());

    assert_eq!(
        outcome.consistency_status,
        ConsistencyStatus::PartiallyCompleted
    );
    assert!(!outcome.is_complete());
    assert_eq!(
        outcome.failed_step,
        Some(StepId::AppendRegistrationTransaction)
    );
    assert_eq!(
        outcome.created_object_id.as_ref().unwrap().as_str(),
        "asset-0001"
    );
    assert_eq!(outcome.created_event_ids.len(), 1);
    assert!(outcome.created_transaction_ids.is_empty());
    assert!(!outcome.recovery_guidance.is_empty());
    assert_eq!(app.object_count(), 1);
    assert_eq!(app.event_count(), 1);
    assert_eq!(app.transaction_count(), 0);

    let report = outcome.to_cli_report();
    assert!(report.contains("consistency_status: PartiallyCompleted"));
    assert!(report.contains("created_object_id: asset-0001"));
    assert!(report.contains("created_event_ids: event-0001"));
    assert!(report.contains("created_transaction_ids: none"));
}

#[test]
fn record_calibration_accepted_appends_events_level2_transaction_and_updates_asset() {
    let mut app = DemoApp::new();
    let (asset_id, registration_transaction_id) = register_demo_asset(&mut app);

    let outcome = app.record_calibration(RecordCalibrationInput::accepted(asset_id.clone()));

    assert_eq!(outcome.consistency_status, ConsistencyStatus::Complete);
    assert_eq!(outcome.created_event_ids.len(), 2);
    assert_eq!(outcome.created_transaction_ids.len(), 1);

    let performed = app.read_event(&outcome.created_event_ids[0]).unwrap();
    let accepted = app.read_event(&outcome.created_event_ids[1]).unwrap();
    assert_eq!(
        performed.event_type,
        asset_calibration_performed_event_type_ref()
    );
    assert_eq!(
        accepted.event_type,
        asset_calibration_accepted_event_type_ref()
    );
    assert!(performed.append_sequence < accepted.append_sequence);

    let calibration_transaction = app
        .read_transaction(&outcome.created_transaction_ids[0])
        .unwrap();
    assert_eq!(calibration_transaction.level, TransactionLevel::Level2);
    assert_eq!(
        calibration_transaction.prior_reference,
        Some(PriorReference::Transaction(registration_transaction_id))
    );
    assert_eq!(calibration_transaction.prior_transaction_hash, None);
    assert!(calibration_transaction.transaction_hash.is_some());

    let asset = app.read_asset(&asset_id).unwrap();
    assert_eq!(asset.version, Version::new(2));
    assert_eq!(text_property_value(&asset, "status"), "in_service");
    assert_eq!(
        text_property_value(&asset, "next_calibration_due"),
        "2027-07-15T10:00:00Z"
    );
}

#[test]
fn record_calibration_rejected_appends_only_performed_event() {
    let mut app = DemoApp::new();
    let (asset_id, _) = register_demo_asset(&mut app);

    let outcome = app.record_calibration(RecordCalibrationInput::rejected(asset_id.clone()));

    assert_eq!(outcome.consistency_status, ConsistencyStatus::Complete);
    assert_eq!(outcome.created_event_ids.len(), 1);
    assert!(outcome.created_transaction_ids.is_empty());

    let performed = app.read_event(&outcome.created_event_ids[0]).unwrap();
    assert_eq!(
        performed.event_type,
        asset_calibration_performed_event_type_ref()
    );
    assert_eq!(
        performed.payload.get("outcome"),
        Some(&PropertyValue::EnumValue("rejected".to_owned()))
    );

    let asset = app.read_asset(&asset_id).unwrap();
    assert_eq!(asset.version, Version::initial());
    assert_eq!(text_property_value(&asset, "status"), "registered");
    assert_eq!(app.transaction_count(), 1);
}

#[test]
fn record_calibration_before_registration_is_rejected_before_event_or_transaction_append() {
    let mut app = DemoApp::new();

    let outcome = app.record_calibration(RecordCalibrationInput::accepted(ObjectId::new(
        "asset-0001",
    )));

    assert_eq!(
        outcome.consistency_status,
        ConsistencyStatus::FailedBeforeMutation
    );
    assert_eq!(outcome.failed_step, Some(StepId::ValidateCalibrationInput));
    assert!(outcome.created_event_ids.is_empty());
    assert!(outcome.created_transaction_ids.is_empty());
    assert_eq!(app.object_count(), 0);
    assert_eq!(app.event_count(), 0);
    assert_eq!(app.transaction_count(), 0);
}

#[test]
fn calibration_transaction_commit_failure_rolls_back_object_update_in_command() {
    let mut app = DemoApp::new();
    let (asset_id, _) = register_demo_asset(&mut app);
    app.fail_next_calibration_transaction_commit();

    let outcome = app.record_calibration(RecordCalibrationInput::accepted(asset_id.clone()));

    assert_eq!(
        outcome.consistency_status,
        ConsistencyStatus::PartiallyCompleted
    );
    assert_eq!(
        outcome.failed_step,
        Some(StepId::CommitCalibrationUnitOfWork)
    );
    assert_eq!(outcome.created_event_ids.len(), 2);
    assert!(outcome.created_transaction_ids.is_empty());

    let asset = app.read_asset(&asset_id).unwrap();
    assert_eq!(asset.version, Version::initial());
    assert_eq!(text_property_value(&asset, "status"), "registered");
    assert_eq!(app.transaction_count(), 1);
    assert!(outcome
        .recovery_guidance
        .contains("Object update is not durably visible"));
}

#[test]
fn show_asset_renders_current_asset_state() {
    let mut app = DemoApp::new();
    let (asset_id, _) = register_demo_asset(&mut app);
    let calibration = app.record_calibration(RecordCalibrationInput::accepted(asset_id.clone()));
    assert_eq!(calibration.consistency_status, ConsistencyStatus::Complete);

    let report = app.show_asset(&asset_id).unwrap();

    assert!(report.contains("Asset asset-0001"));
    assert!(report.contains("object_type: asset.equipment@1"));
    assert!(report.contains("version: 2"));
    assert!(report.contains("status: in_service"));
    assert!(report.contains("next_calibration_due: 2027-07-15T10:00:00Z"));
}

#[test]
fn show_timeline_ordering_is_deterministic() {
    fn timeline() -> String {
        let mut app = DemoApp::new();
        let (asset_id, _) = register_demo_asset(&mut app);
        let calibration =
            app.record_calibration(RecordCalibrationInput::accepted(asset_id.clone()));
        assert_eq!(calibration.consistency_status, ConsistencyStatus::Complete);
        app.show_timeline(&asset_id).unwrap()
    }

    let first = timeline();
    let second = timeline();

    assert_eq!(first, second);
    assert!(first.contains("Events (3; Query Engine authorized read):"));
    assert!(first.contains("Transactions (2; Query Engine authorized read):"));

    let registered_event = first.find("event 1 event-0001 asset.registered@1").unwrap();
    let performed_event = first
        .find("event 2 event-0002 asset.calibration_performed@1")
        .unwrap();
    let accepted_event = first
        .find("event 3 event-0003 asset.calibration_accepted@1")
        .unwrap();
    assert!(registered_event < performed_event);
    assert!(performed_event < accepted_event);

    let registration_transaction = first.find("transaction 1 txn-0001 level=level-1").unwrap();
    let calibration_transaction = first.find("transaction 2 txn-0002 level=level-2").unwrap();
    assert!(registration_transaction < calibration_transaction);
    assert!(first.contains("prior_reference: transaction:txn-0001"));
    assert!(first.contains("transaction_hash: demo-noncrypto-"));
}

#[test]
fn show_timeline_filters_out_unrelated_asset_records() {
    let mut app = DemoApp::new();
    let (first_asset_id, _) = register_demo_asset(&mut app);
    let calibration =
        app.record_calibration(RecordCalibrationInput::accepted(first_asset_id.clone()));
    assert_eq!(calibration.consistency_status, ConsistencyStatus::Complete);

    let mut second_input = RegisterAssetInput::demo();
    second_input.identity_label = "Scale B-200".to_owned();
    second_input.serial_number = "SN-200".to_owned();
    let second_registration = app.register_asset(second_input);
    assert_eq!(
        second_registration.consistency_status,
        ConsistencyStatus::Complete
    );
    assert_eq!(
        second_registration
            .created_object_id
            .as_ref()
            .unwrap()
            .as_str(),
        "asset-0002"
    );

    let timeline = app.show_timeline(&first_asset_id).unwrap();

    assert!(timeline.contains("event-0001"));
    assert!(timeline.contains("event-0002"));
    assert!(timeline.contains("event-0003"));
    assert!(timeline.contains("txn-0001"));
    assert!(timeline.contains("txn-0002"));
    assert!(!timeline.contains("asset-0002"));
    assert!(!timeline.contains("event-0004"));
    assert!(!timeline.contains("txn-0003"));
}

#[test]
fn run_demo_output_is_byte_identical_for_fixed_inputs() {
    fn run() -> String {
        DemoApp::new().run_demo()
    }

    let first = run();
    let second = run();

    assert_eq!(first, second);
    assert!(first.contains("VS-001 traceable asset registration demo"));
    assert!(first.contains("register-asset outcome"));
    assert!(first.contains("record-calibration outcome"));
    assert!(first.contains("show-asset"));
    assert!(first.contains("show-timeline"));
    assert!(first.contains("consistency_status: Complete"));
    assert!(first.contains("event 3 event-0003 asset.calibration_accepted@1"));
    assert!(first.contains("transaction 2 txn-0002 level=level-2"));
}

#[test]
fn query_assets_executes_authorized_one_shot_query_over_registered_object_runtime_data() {
    let mut app = DemoApp::new();
    register_demo_asset(&mut app);

    let report = app.query_assets().unwrap();

    assert!(report.contains("items (1):"));
    assert!(report.contains("asset-0001"));
    assert!(report.contains("identity_label: Scale A-100"));
    assert!(report.contains("completeness: incomplete (component-api-not-available)"));
}

#[test]
fn query_assets_on_a_fresh_app_returns_no_items() {
    // With nothing registered yet, the authorization policy grants no rules,
    // so the default-deny policy excludes everything the Object Runtime holds
    // (which is itself empty here too).
    let mut app = DemoApp::new();

    let report = app.query_assets().unwrap();

    assert!(report.contains("items (0):"));
}

#[test]
fn object_runtime_query_source_excludes_records_denied_by_security_policy() {
    let store = DemoObjectAndTransactionStore::default();
    let object_runtime = ObjectRuntime::new(store, DeterministicObjectIds::new("asset"));
    register_object_metadata(&object_runtime).unwrap();
    let allowed = object_runtime
        .create_object(test_asset_create_request())
        .unwrap();
    let denied = object_runtime
        .create_object(test_asset_create_request())
        .unwrap();
    assert_eq!(allowed.object_id.as_str(), "asset-0001");
    assert_eq!(denied.object_id.as_str(), "asset-0002");

    let source = QuerySourceRef::new("object-runtime.asset");
    let provider =
        ObjectRuntimeQuerySource::new(source.clone(), asset_object_type_ref(), object_runtime);
    let authorization_provider = demo_query_security_engine(
        source.as_str(),
        ASSET_OBJECT_TYPE_NAME,
        [allowed.object_id.as_str().to_owned()],
    )
    .unwrap();

    let query = QueryDefinition::new(
        source,
        TemporalScope::Current,
        None,
        PartialResultPolicy::AllowIncomplete,
        PresentationType::RecordSet,
    )
    .with_predicate(Predicate::AlwaysTrue);
    let request = QueryExecutionRequest {
        query,
        caller_context: QueryCallerPermissionContext::new("demo-operator"),
        result_id: QueryResultId::new("test-query"),
        pagination: Pagination::unpaginated(),
    };

    let result = QueryEngine::new()
        .execute_one_shot(&provider, &authorization_provider, request)
        .unwrap();

    assert_eq!(result.items.len(), 1);
    assert!(result.items[0]
        .provenance
        .source_record_ids
        .contains(allowed.object_id.as_str()));
    assert!(!result.items[0]
        .provenance
        .source_record_ids
        .contains(denied.object_id.as_str()));
}

#[test]
fn query_asset_events_selects_by_asset_inside_query_engine_in_append_order() {
    let mut app = DemoApp::new();
    let (first_asset_id, _) = register_demo_asset(&mut app);
    let calibration =
        app.record_calibration(RecordCalibrationInput::accepted(first_asset_id.clone()));
    assert_eq!(calibration.consistency_status, ConsistencyStatus::Complete);

    let mut second_input = RegisterAssetInput::demo();
    second_input.identity_label = "Scale B-200".to_owned();
    second_input.serial_number = "SN-200".to_owned();
    let second = app.register_asset(second_input);
    assert_eq!(second.consistency_status, ConsistencyStatus::Complete);

    let report = app.query_asset_events(&first_asset_id).unwrap();

    assert!(report.contains("items (3):"));
    let registered = report.find("event-0001").unwrap();
    let performed = report.find("event-0002").unwrap();
    let accepted = report.find("event-0003").unwrap();
    assert!(registered < performed && performed < accepted);
    assert!(!report.contains("event-0004"));
    assert!(!report.contains("asset-0002"));
    assert!(report.contains("completeness: incomplete (component-api-not-available)"));
}

#[test]
fn query_asset_events_on_a_fresh_app_returns_no_items() {
    let mut app = DemoApp::new();

    let report = app
        .query_asset_events(&ObjectId::new("asset-0001"))
        .unwrap();

    assert!(report.contains("items (0):"));
}

#[test]
fn event_query_source_excludes_events_denied_by_security_policy() {
    let store = DemoEventStore::default();
    let engine = EventEngine::new(
        store,
        DeterministicEventIds::new("event"),
        DeterministicAppendSequences::new(),
    );
    register_event_metadata(&engine).unwrap();
    let mut appended = Vec::new();
    for _ in 0..2 {
        let result = engine
            .append_event(open_eqms_event_engine::AppendEventRequest {
                event_type: asset_registered_event_type_ref(),
                payload: BTreeMap::from([
                    (
                        "asset_id".to_owned(),
                        PropertyValue::Reference(ObjectId::new("asset-0001")),
                    ),
                    enum_property("asset_class", "machine"),
                    datetime_property("registered_at", "2026-07-15T10:00:00Z"),
                ]),
                occurred_at: open_eqms_event_engine::types::EventTimestamp::new(
                    "2026-07-15T10:00:00Z",
                ),
                recorded_at: open_eqms_event_engine::types::EventTimestamp::new(
                    "2026-07-15T10:00:01Z",
                ),
                source: open_eqms_event_engine::types::EventSource::new("test"),
                object_refs: BTreeSet::new(),
                correlation_id: None,
                causation_id: None,
            })
            .unwrap();
        appended.push(result.event_id);
    }

    let source = QuerySourceRef::new("event-engine.test");
    let provider = EventEngineQuerySource::new(
        source.clone(),
        vec![asset_registered_event_type_ref()],
        engine,
    );
    let authorization_provider = demo_query_security_engine_for_records(
        source.as_str(),
        [(
            ASSET_REGISTERED_EVENT_TYPE_NAME.to_owned(),
            appended[0].to_string(),
        )],
    )
    .unwrap();
    let query = QueryDefinition::new(
        source,
        TemporalScope::Current,
        None,
        PartialResultPolicy::AllowIncomplete,
        PresentationType::Timeline,
    );
    let request = QueryExecutionRequest {
        query,
        caller_context: QueryCallerPermissionContext::new("demo-operator"),
        result_id: QueryResultId::new("test-event-query"),
        pagination: Pagination::unpaginated(),
    };

    let result = QueryEngine::new()
        .execute_one_shot(&provider, &authorization_provider, request)
        .unwrap();

    assert_eq!(result.items.len(), 1);
    assert!(result.items[0]
        .provenance
        .source_record_ids
        .contains(&appended[0].to_string()));
}

#[test]
fn query_asset_transactions_selects_by_asset_in_append_order_with_integrity() {
    let mut app = DemoApp::new();
    let (first_asset_id, _) = register_demo_asset(&mut app);
    let calibration =
        app.record_calibration(RecordCalibrationInput::accepted(first_asset_id.clone()));
    assert_eq!(calibration.consistency_status, ConsistencyStatus::Complete);

    let mut second_input = RegisterAssetInput::demo();
    second_input.identity_label = "Scale B-200".to_owned();
    second_input.serial_number = "SN-200".to_owned();
    let second = app.register_asset(second_input);
    assert_eq!(second.consistency_status, ConsistencyStatus::Complete);

    let report = app.query_asset_transactions(&first_asset_id).unwrap();

    assert!(report.contains("items (2):"));
    let registration = report.find("txn-0001").unwrap();
    let calibration_txn = report.find("txn-0002").unwrap();
    assert!(registration < calibration_txn);
    assert!(!report.contains("txn-0003"));
    assert!(report.contains("operation: asset.calibration.accepted"));
    assert!(report.contains("level: level-2"));
    assert!(report.contains("transaction_hash: demo-noncrypto-"));
    assert!(report.contains("transaction-engine=unavailable"));
}

#[test]
fn query_asset_transactions_on_a_fresh_app_returns_no_items() {
    let app = DemoApp::new();

    let report = app
        .query_asset_transactions(&ObjectId::new("asset-0001"))
        .unwrap();

    assert!(report.contains("items (0):"));
}

#[test]
fn transition_asset_pairs_object_update_level2_transaction_and_event() {
    let mut app = DemoApp::new();
    let (asset_id, registration_txn) = register_demo_asset(&mut app);

    let entry = app.transition_asset(&asset_id, "draft").unwrap();
    let review = app.transition_asset(&asset_id, "under_review").unwrap();

    assert_eq!(entry.prior_node, None);
    assert_eq!(review.prior_node.as_ref().unwrap().as_str(), "draft");
    assert_eq!(review.new_node.as_str(), "under_review");
    assert!(entry.event_id.is_some() && review.event_id.is_some());

    let asset = app.read_asset(&asset_id).unwrap();
    assert_eq!(
        text_property_value(&asset, "process.asset.review.current_node"),
        "under_review"
    );
    assert_eq!(asset.version, Version::new(3));

    let transaction = app.read_transaction(&review.transaction_id).unwrap();
    assert_eq!(transaction.level, TransactionLevel::Level2);
    assert_eq!(transaction.object_id, asset_id);
    assert_eq!(
        transaction.prior_reference,
        Some(PriorReference::Transaction(entry.transaction_id.clone()))
    );
    assert_ne!(entry.transaction_id, registration_txn);

    let event = app.read_event(review.event_id.as_ref().unwrap()).unwrap();
    assert_eq!(event.event_type.name, "process.transitioned");
    assert!(event.object_refs.contains(&asset_id));
}

#[test]
fn illegal_transition_is_rejected_without_new_records() {
    let mut app = DemoApp::new();
    let (asset_id, _) = register_demo_asset(&mut app);
    app.transition_asset(&asset_id, "draft").unwrap();
    let events_before = app.event_count();
    let transactions_before = app.transaction_count();

    let error = app.transition_asset(&asset_id, "approved").unwrap_err();

    assert!(!error.is_empty());
    assert_eq!(app.event_count(), events_before);
    assert_eq!(app.transaction_count(), transactions_before);
    let asset = app.read_asset(&asset_id).unwrap();
    assert_eq!(
        text_property_value(&asset, "process.asset.review.current_node"),
        "draft"
    );
}

#[test]
fn process_transitions_appear_in_the_query_engine_timeline() {
    let mut app = DemoApp::new();
    let (asset_id, _) = register_demo_asset(&mut app);
    app.transition_asset(&asset_id, "draft").unwrap();
    app.transition_asset(&asset_id, "under_review").unwrap();

    let timeline = app.show_timeline(&asset_id).unwrap();

    assert!(timeline.contains("Events (3; Query Engine authorized read):"));
    assert!(timeline.contains("process.transitioned@1"));
    assert!(timeline.contains("transition_name: submit_for_review"));
    assert!(timeline.contains("Transactions (3; Query Engine authorized read):"));
    assert!(timeline.contains("level=level-2 operation=process.asset.review.transition."));
}

fn command(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| (*arg).to_owned()).collect()
}

fn run_and_journal(
    app: &mut DemoApp,
    journal: &mut Vec<Vec<String>>,
    args: &[&str],
) -> cli::CommandOutput {
    let args = command(args);
    let output = cli::run_command(app, &args);
    if cli::is_mutating(&args[0]) && output.exit_code != cli::USAGE_EXIT_CODE {
        journal.push(args);
    }
    output
}

fn temp_journal_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "open-eqms-demo-test-{}-{name}.journal",
        std::process::id()
    ))
}

#[test]
fn journal_encoding_round_trips_awkward_arguments() {
    let args = command(&[
        "record-calibration",
        "--note=two\nlines\tand a tab",
        "back\\slash",
        "carriage\rreturn",
        "",
        "plain with spaces",
    ]);

    let line = journal::encode_command(&args);

    assert!(!line.contains('\n') && !line.contains('\r'));
    assert_eq!(journal::decode_command(&line).unwrap(), args);
}

#[test]
fn journal_rejects_unknown_escapes_and_truncated_escapes() {
    assert!(journal::decode_command("show-asset\\x").is_err());
    assert!(journal::decode_command("show-asset\\").is_err());
}

#[test]
fn journal_file_appends_in_order_and_a_missing_file_is_empty() {
    let path = temp_journal_path("append");
    let _ = std::fs::remove_file(&path);
    let journal = journal::Journal::at(path.clone());
    assert!(journal.load().unwrap().is_empty());

    journal.append(&command(&["register-asset"])).unwrap();
    journal
        .append(&command(&["transition-asset", "asset-0001", "draft"]))
        .unwrap();

    assert_eq!(
        journal.load().unwrap(),
        vec![
            command(&["register-asset"]),
            command(&["transition-asset", "asset-0001", "draft"]),
        ]
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn corrupt_journal_line_is_reported_with_its_position() {
    let path = temp_journal_path("corrupt");
    std::fs::write(&path, "register-asset\nshow-asset\\x\n").unwrap();

    let error = journal::Journal::at(path.clone()).load().unwrap_err();

    assert!(error.contains("line 2"), "{error}");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn only_state_changing_commands_are_mutating() {
    for name in ["register-asset", "record-calibration", "transition-asset"] {
        assert!(cli::is_mutating(name));
    }
    for name in [
        "show-asset",
        "show-timeline",
        "query-assets",
        "query-events",
        "query-transactions",
        "run-demo",
        "help",
    ] {
        assert!(!cli::is_mutating(name));
    }
}

#[test]
fn usage_errors_use_the_usage_exit_code_and_change_nothing() {
    let mut app = DemoApp::new();

    for args in [
        &["register-asset", "--bogus=1"][..],
        &["show-asset"][..],
        &["transition-asset", "asset-0001"][..],
        &["no-such-command"][..],
    ] {
        let output = cli::run_command(&mut app, &command(args));
        assert_eq!(output.exit_code, cli::USAGE_EXIT_CODE, "{args:?}");
        assert!(output.stdout.is_empty() || args[0] == "no-such-command");
        assert!(!output.stderr.is_empty());
    }
    assert_eq!(app.object_count(), 0);
    assert_eq!(app.event_count(), 0);
    assert_eq!(app.transaction_count(), 0);
}

#[test]
fn reading_an_unknown_asset_fails_without_the_usage_exit_code() {
    let mut app = DemoApp::new();

    let output = cli::run_command(&mut app, &command(&["show-asset", "asset-9999"]));

    assert_eq!(output.exit_code, 1);
    assert!(output.stderr.contains("asset-9999"));
}

#[test]
fn replaying_the_journal_reproduces_state_across_separate_runs() {
    let mut original = DemoApp::new();
    let mut journal = Vec::new();
    for args in [
        &["register-asset"][..],
        &["record-calibration"][..],
        &["transition-asset", "asset-0001", "draft"][..],
        &["transition-asset", "asset-0001", "approved"][..],
        &["transition-asset", "asset-0001", "under_review"][..],
        &[
            "register-asset",
            "--identity-label=Gauge B",
            "--serial-number=SN-2",
        ][..],
        &[
            "record-calibration",
            "--asset-id=asset-0002",
            "--note=two\nlines\tand a tab",
        ][..],
    ] {
        run_and_journal(&mut original, &mut journal, args);
    }
    assert_eq!(journal.len(), 7);

    let stored = journal
        .iter()
        .map(|args| journal::decode_command(&journal::encode_command(args)).unwrap())
        .collect::<Vec<_>>();
    let mut restored = DemoApp::new();
    for args in &stored {
        cli::run_command(&mut restored, args);
    }

    for read in [
        &["show-asset", "asset-0001"][..],
        &["show-asset", "asset-0002"][..],
        &["show-timeline", "asset-0001"][..],
        &["show-timeline", "asset-0002"][..],
        &["query-assets"][..],
        &["query-events", "asset-0002"][..],
        &["query-transactions", "asset-0001"][..],
    ] {
        let before = cli::run_command(&mut original, &command(read));
        let after = cli::run_command(&mut restored, &command(read));
        assert_eq!(before.exit_code, 0, "{read:?}");
        assert_eq!(before.stdout, after.stdout, "{read:?}");
    }
    assert_eq!(restored.object_count(), original.object_count());
    assert_eq!(restored.event_count(), original.event_count());
    assert_eq!(restored.transaction_count(), original.transaction_count());
}

#[test]
fn command_lines_split_on_whitespace_and_honour_double_quotes() {
    assert_eq!(
        cli::split_command_line(r#"register-asset --identity-label="Gauge B 2" --model=X"#)
            .unwrap(),
        command(&["register-asset", "--identity-label=Gauge B 2", "--model=X"])
    );
    assert_eq!(
        cli::split_command_line("  show-asset   asset-0001  ").unwrap(),
        command(&["show-asset", "asset-0001"])
    );
    assert_eq!(
        cli::split_command_line(r#"record-calibration --note="" "#).unwrap(),
        command(&["record-calibration", "--note="])
    );
    assert_eq!(
        cli::split_command_line(r#"a """#).unwrap(),
        command(&["a", ""])
    );
    assert!(cli::split_command_line("   ").unwrap().is_empty());
    assert!(cli::split_command_line(r#"show-asset "asset-0001"#).is_err());
}

fn run_shell_session(journal_name: &str, input: &str) -> (i32, String, String, DemoApp) {
    let path = temp_journal_path(journal_name);
    let _ = std::fs::remove_file(&path);
    let journal = journal::Journal::at(path.clone());
    let mut app = DemoApp::new();
    let mut out = Vec::new();
    let mut err = Vec::new();

    let code = session::run_shell(
        &mut app,
        &journal,
        std::io::Cursor::new(input.to_owned()),
        &mut out,
        &mut err,
        false,
    );

    let _ = std::fs::remove_file(&path);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
        app,
    )
}

#[test]
fn shell_keeps_state_between_commands_and_stops_at_exit() {
    let (code, out, err, app) = run_shell_session(
        "shell-state",
        r#"register-asset --identity-label="Gauge B 2"
transition-asset asset-0001 draft
show-asset asset-0001
exit
register-asset
"#,
    );

    assert_eq!(code, 0);
    assert!(err.is_empty(), "{err}");
    assert!(out.contains("created_object_id: asset-0001"));
    assert!(out.contains("identity_label: Gauge B 2 [en]"));
    assert!(out.contains("process.asset.review.current_node: draft"));
    assert_eq!(app.object_count(), 1, "nothing after exit may run");
}

#[test]
fn shell_reports_errors_and_keeps_going() {
    let (code, out, err, _) = run_shell_session(
        "shell-errors",
        r#"bogus
show-asset
register-asset --bogus=1
run-demo
shell
show-asset "unterminated
register-asset
query-assets
"#,
    );

    assert_eq!(code, 0);
    assert!(err.contains("unknown command: bogus"));
    assert!(err.contains("show-asset requires <asset-id>"));
    assert!(err.contains("unknown register-asset field: bogus"));
    assert!(err.contains("run-demo starts from an empty state"));
    assert!(err.contains("already in the shell"));
    assert!(err.contains("unterminated double quote"));
    assert!(out.contains("created_object_id: asset-0001"));
    assert!(out.contains("items (1):"));
}

#[test]
fn shell_records_only_state_changing_commands_in_the_journal() {
    let path = temp_journal_path("shell-journal");
    let _ = std::fs::remove_file(&path);
    let journal = journal::Journal::at(path.clone());
    let mut app = DemoApp::new();

    session::run_shell(
        &mut app,
        &journal,
        std::io::Cursor::new(
            "register-asset\nshow-asset asset-0001\nregister-asset --bogus=1\nquery-assets\n"
                .to_owned(),
        ),
        Vec::new(),
        Vec::new(),
        false,
    );

    assert_eq!(journal.load().unwrap(), vec![command(&["register-asset"])]);
    let mut restored = DemoApp::new();
    session::replay_journal(&mut restored, &journal).unwrap();
    assert_eq!(restored.object_count(), 1);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn shell_stops_with_the_journal_failure_code_when_the_journal_cannot_be_written() {
    let directory = std::env::temp_dir().join(format!(
        "open-eqms-demo-test-{}-missing-dir",
        std::process::id()
    ));
    let journal = journal::Journal::at(directory.join("state.journal"));
    let mut app = DemoApp::new();
    let mut err = Vec::new();

    let code = session::run_shell(
        &mut app,
        &journal,
        std::io::Cursor::new("register-asset\nquery-assets\n".to_owned()),
        Vec::new(),
        &mut err,
        false,
    );

    assert_eq!(code, session::JOURNAL_FAILURE_EXIT_CODE);
    assert!(String::from_utf8(err).unwrap().contains("journal"));
    assert_eq!(
        app.object_count(),
        1,
        "the command ran before the journal failed"
    );
}

#[test]
fn object_runtime_query_source_traverses_object_relations_through_the_query_engine() {
    use open_eqms_object_runtime::types::{
        PropertyDefinition, RelationCardinality, RelationDefinition, StructuralConstraints,
    };
    use open_eqms_object_runtime::RelationUpdateRequest;
    use open_eqms_query_engine::{TraversalDirection, TraversalSpec};
    use open_eqms_runtime_contracts::PropertyValueKind;

    let node_type = ObjectTypeRef::new("test.node", 1);
    let object_runtime = ObjectRuntime::new(
        DemoObjectAndTransactionStore::default(),
        DeterministicObjectIds::new("node"),
    );
    object_runtime
        .register_object_type(ObjectTypeDefinition::new(
            node_type.clone(),
            BTreeMap::from([(
                "name".to_owned(),
                PropertyDefinition::new(
                    "name",
                    PropertyValueKind::Text,
                    true,
                    StructuralConstraints::default(),
                ),
            )]),
            BTreeMap::from([(
                "depends-on".to_owned(),
                RelationDefinition::new("depends-on", RelationCardinality::new(0, None)),
            )]),
            None,
        ))
        .unwrap();
    let mut created = Vec::new();
    for name in ["first", "second", "third"] {
        let mut request = test_asset_create_request();
        request.object_type = node_type.clone();
        request.properties = BTreeMap::from([text_property("name", name)]);
        created.push(object_runtime.create_object(request).unwrap());
    }
    // node-0001 depends-on node-0002, node-0002 depends-on node-0003
    for (from, to) in [(0, 1), (1, 2)] {
        let source = object_runtime
            .read_object(&created[from].object_id)
            .unwrap();
        object_runtime
            .add_relation(RelationUpdateRequest {
                object_id: source.id.clone(),
                base_version: source.version,
                relation: open_eqms_object_runtime::types::Relation::new(
                    "depends-on",
                    created[to].object_id.clone(),
                ),
            })
            .unwrap();
    }

    let source = QuerySourceRef::new("object-runtime.node");
    let provider = ObjectRuntimeQuerySource::new(source.clone(), node_type.clone(), object_runtime);
    let authorization_provider = demo_query_security_engine(
        source.as_str(),
        "test.node",
        created
            .iter()
            .map(|object| object.object_id.as_str().to_owned()),
    )
    .unwrap();
    let query = QueryDefinition::new(
        source,
        TemporalScope::Current,
        Some(TraversalSpec::new(
            TraversalDirection::Outbound,
            2,
            BTreeSet::from(["depends-on".to_owned()]),
        )),
        PartialResultPolicy::AllowIncomplete,
        PresentationType::LinkedObjectView,
    )
    .with_predicate(Predicate::Equals {
        field: "name".to_owned(),
        value: PropertyValue::Text {
            value: "first".to_owned(),
            language: Some("en".to_owned()),
        },
    });

    let result = QueryEngine::new()
        .execute_one_shot(
            &provider,
            &authorization_provider,
            QueryExecutionRequest {
                query,
                caller_context: QueryCallerPermissionContext::new("demo-operator"),
                result_id: QueryResultId::new("test-traversal"),
                pagination: Pagination::unpaginated(),
            },
        )
        .unwrap();

    let reached = result
        .items
        .iter()
        .map(|item| {
            (
                item.provenance
                    .source_record_ids
                    .iter()
                    .next()
                    .unwrap()
                    .clone(),
                item.traversal.as_ref().unwrap().depth,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        reached,
        vec![
            ("node-0001".to_owned(), 0),
            ("node-0002".to_owned(), 1),
            ("node-0003".to_owned(), 2),
        ]
    );
}

const QUALITY_SCENARIO: &str = r#"define-level System 1
define-level Process 2
define-level Step 3
add-subject "Cooling line" System
add-subject "Cooling process" Process --parent=q-0004
add-subject "Quench step" Step --parent=q-0005
define-characteristic "Cycle time" --kind=process --value-space=quantitative --unit=s --domain=functional
define-characteristic "Water temperature" --kind=process --value-space=quantitative --unit=C --domain=thermal --significance=special
define-characteristic "Part hardness" --kind=product --value-space=quantitative --unit=HRC --significance=critical
define-characteristic "Operator competence" --kind=human --value-space=ordinal
assign-characteristic q-0007 q-0005 --requirement="<= 30 s"
assign-characteristic q-0008 q-0006 --role=controlled --requirement="20-30 C"
assign-characteristic q-0009 q-0004 --requirement=">= 55 HRC"
assign-characteristic q-0010 q-0006 --role=observed
"#;
// Assignments: q-0011 cycle time, q-0012 water temperature, q-0013 hardness, q-0014 competence.

fn run_line(app: &mut DemoApp, line: &str) -> cli::CommandOutput {
    cli::run_command(app, &cli::split_command_line(line).unwrap())
}

fn run_ok(app: &mut DemoApp, line: &str) -> String {
    let output = run_line(app, line);
    assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    output.stdout
}

fn run_rejected(app: &mut DemoApp, line: &str) -> String {
    let output = run_line(app, line);
    assert_eq!(
        output.exit_code, 1,
        "{line} should be rejected: {}",
        output.stdout
    );
    output.stderr
}

fn quality_app() -> DemoApp {
    let mut app = DemoApp::new();
    for line in QUALITY_SCENARIO.lines() {
        run_ok(&mut app, line);
    }
    app
}

#[test]
fn characteristics_outline_follows_the_configurable_structure_levels() {
    let mut app = quality_app();

    let outline = run_ok(&mut app, "show-characteristics");

    let line = outline.find("q-0004 Cooling line (level: System)").unwrap();
    let process = outline
        .find("q-0005 Cooling process (level: Process)")
        .unwrap();
    let step = outline.find("q-0006 Quench step (level: Step)").unwrap();
    assert!(line < process && process < step);
    assert_eq!(
        outline.matches("q-0005 Cooling process").count(),
        1,
        "no repeated subtrees"
    );
    assert!(outline.contains("q-0012 Water temperature [process, thermal, special] controlled"));
    assert!(outline.contains("requirement: 20-30 C"));
    assert!(outline.contains("definition v1"));

    let subtree = run_ok(&mut app, "show-characteristics q-0005");
    assert!(!subtree.contains("Cooling line"));
    assert!(subtree.contains("Quench step"));
}

#[test]
fn an_organization_can_define_its_own_levels() {
    let mut app = DemoApp::new();
    run_ok(&mut app, r#"define-level "Sub-step" 7"#);
    run_ok(&mut app, r#"add-subject "Torque check" "Sub-step""#);

    let outline = run_ok(&mut app, "show-characteristics");

    assert!(outline.contains("Torque check (level: Sub-step)"));
    assert!(run_rejected(&mut app, r#"define-level "Sub-step" 8"#).contains("already exists"));
    assert!(
        run_rejected(&mut app, "add-subject Orphan Nowhere").contains("unknown structure level")
    );
    assert!(run_rejected(&mut app, "define-level Bad notanumber").contains("rank must be a number"));
}

#[test]
fn a_value_needs_a_basis_and_its_reference() {
    let mut app = quality_app();

    assert!(run_rejected(&mut app, "record-value q-0012 24").contains("--basis is required"));
    assert!(
        run_rejected(&mut app, "record-value q-0012 24 --basis=measured")
            .contains("needs --reference=<method>")
    );
    assert!(run_rejected(
        &mut app,
        "record-value q-0012 24 --basis=guessed --reference=x"
    )
    .contains("not allowed"));
    assert!(run_rejected(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=gauge --assessor=me"
    )
    .contains("belong to assessed values only"));
    assert!(run_rejected(
        &mut app,
        "record-value q-0012 hot --basis=measured --reference=gauge"
    )
    .contains("is quantitative"));
    assert!(run_rejected(
        &mut app,
        "record-value q-0012 24 --basis=inherited --reference=q-9999"
    )
    .contains("is not a quality.assignment"));
    assert!(run_rejected(
        &mut app,
        "record-value q-0004 24 --basis=measured --reference=g"
    )
    .contains("is not a quality.assignment"));

    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=thermocouple",
    );
    let outline = run_ok(&mut app, "show-characteristics");
    assert!(outline.contains("value: 24 C (measured: thermocouple)"));
}

#[test]
fn a_subjective_value_names_its_scale_assessor_and_rationale_and_stays_flagged() {
    let mut app = quality_app();

    let error = run_rejected(
        &mut app,
        r#"record-value q-0014 3 --basis=assessed --reference="1-5 scale""#,
    );
    assert!(error.contains("--assessor is missing") || error.contains("--rationale is missing"));

    run_ok(
        &mut app,
        r#"record-value q-0014 3 --basis=assessed --reference="1-5 scale" --assessor="QA lead" --rationale="observed 3 shifts""#,
    );
    let outline = run_ok(&mut app, "show-characteristics");

    assert!(outline
        .contains("[SUBJECTIVE: scale 1-5 scale, assessor QA lead, rationale: observed 3 shifts]"));
    assert!(
        !outline.contains("(assessed:"),
        "never shown like a measured value"
    );
}

#[test]
fn assignments_and_dependencies_reject_duplicates_and_unknown_ends() {
    let mut app = quality_app();

    assert!(
        run_rejected(&mut app, "assign-characteristic q-0007 q-0005").contains("already assigned")
    );
    assert!(
        run_rejected(&mut app, "assign-characteristic q-0007 q-9999")
            .contains("is not a quality.subject")
    );
    assert!(
        run_rejected(&mut app, "assign-characteristic q-9999 q-0005")
            .contains("is not a quality.characteristic")
    );
    run_ok(
        &mut app,
        "assign-characteristic q-0007 q-0006 --role=observed",
    );

    run_ok(&mut app, "add-dependency q-0012 q-0013 influences");
    assert!(
        run_rejected(&mut app, "add-dependency q-0012 q-0013 influences")
            .contains("already influences")
    );
    assert!(
        run_rejected(&mut app, "add-dependency q-0012 q-0012 influences")
            .contains("cannot depend on itself")
    );
    assert!(
        run_rejected(&mut app, "add-dependency q-0012 q-9999 influences")
            .contains("is not a quality.assignment")
    );
    assert!(
        run_rejected(&mut app, "add-dependency q-0012 q-0013 causes").contains("is not allowed")
    );
    assert!(run_rejected(
        &mut app,
        "add-dependency q-0011 q-0013 influences --evidence=proven"
    )
    .contains("not allowed"));
}

#[test]
fn dependencies_state_their_evidence_and_never_default_to_causation() {
    let mut app = quality_app();
    run_ok(&mut app, "add-dependency q-0012 q-0013 influences");
    run_ok(
        &mut app,
        "add-dependency q-0011 q-0013 influences --evidence=statistically_observed --direction=positive",
    );

    let outline = run_ok(&mut app, "show-characteristics");

    assert!(outline.contains("--influences/hypothesized/unspecified-->"));
    assert!(outline.contains("--influences/statistically_observed/positive-->"));
    assert!(!outline.contains("experimentally_validated"));
}

#[test]
fn impact_follows_dependencies_across_levels_in_both_directions_within_the_depth() {
    let mut app = quality_app();
    // competence -> water temperature -> hardness, and cycle time -> hardness
    run_ok(&mut app, "add-dependency q-0014 q-0012 influences");
    run_ok(&mut app, "add-dependency q-0012 q-0013 influences");
    run_ok(&mut app, "add-dependency q-0011 q-0013 influences");

    let upstream = run_ok(&mut app, "show-impact q-0013 upstream");
    assert!(upstream.contains("depth 1  q-0012"));
    assert!(upstream.contains("depth 1  q-0011"));
    assert!(upstream.contains("depth 2  q-0014"));
    assert!(upstream.contains("(q-0014 --influences--> q-0012)"));

    let shallow = run_ok(&mut app, "show-impact q-0013 upstream 1");
    assert!(!shallow.contains("q-0014"));

    let downstream = run_ok(&mut app, "show-impact q-0014 downstream");
    assert!(downstream.contains("depth 1  q-0012"));
    assert!(downstream.contains("depth 2  q-0013"));
    assert!(
        !downstream.contains("q-0011"),
        "a sibling cause is not downstream"
    );

    assert!(run_line(&mut app, "show-impact q-0013 sideways").exit_code == 1);
    assert!(run_line(&mut app, "show-impact q-0013 upstream 0").exit_code == 1);
    assert!(run_rejected(&mut app, "show-impact q-0004 upstream")
        .contains("is not a quality.assignment"));
}

#[test]
fn findings_report_gaps_subjective_critical_evidence_and_cycles() {
    let mut app = quality_app();
    run_ok(
        &mut app,
        "define-characteristic Orphan --kind=system --value-space=boolean",
    );
    run_ok(
        &mut app,
        r#"record-value q-0013 58 --basis=assessed --reference="visual scale" --assessor=Ana --rationale=eyeballed"#,
    );
    run_ok(&mut app, "add-dependency q-0012 q-0013 influences");
    run_ok(&mut app, "add-dependency q-0013 q-0012 influences");

    let outline = run_ok(&mut app, "show-characteristics");

    assert!(outline.contains("q-0012 [Water temperature @ Quench step] has no value recorded"));
    assert!(outline.contains("Part hardness @ Cooling line] is critical but its only evidence is a subjective assessment"));
    assert!(outline.contains("is not assigned to any subject"));
    assert!(outline.contains("is part of a cycle"));
    assert!(outline.contains("has no value recorded"));
}

#[test]
fn an_assignment_pins_the_definition_version() {
    let mut app = quality_app();

    let outline = run_ok(&mut app, "show-characteristics");

    assert_eq!(outline.matches("definition v1").count(), 4);
}

#[test]
fn characteristic_changes_leave_an_event_and_a_level2_transaction() {
    let mut app = quality_app();
    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=thermocouple",
    );

    let events = run_ok(&mut app, "query-events q-0012");
    assert!(events.contains("operation: quality.assignment.created"));
    assert!(events.contains("operation: quality.value.recorded"));

    let transactions = run_ok(&mut app, "query-transactions q-0012");
    assert!(transactions.contains("operation: quality.assignment.created"));
    assert!(transactions.contains("level: level-1"));
    assert!(transactions.contains("operation: quality.value.recorded"));
    assert!(transactions.contains("level: level-2"));
    assert!(transactions.contains("transaction_hash: demo-noncrypto-"));
}

#[test]
fn characteristics_state_is_rebuilt_from_the_journal() {
    let mut original = DemoApp::new();
    let mut journal = Vec::new();
    let mut script = QUALITY_SCENARIO
        .lines()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    script.extend([
        "record-value q-0012 24 --basis=measured --reference=thermocouple".to_owned(),
        "add-dependency q-0012 q-0013 influences --evidence=known".to_owned(),
        "record-value q-0012 notanumber --basis=measured --reference=x".to_owned(),
    ]);
    for line in &script {
        let args = cli::split_command_line(line).unwrap();
        let output = cli::run_command(&mut original, &args);
        if cli::is_mutating(&args[0]) && output.exit_code != cli::USAGE_EXIT_CODE {
            journal.push(args);
        }
    }

    let mut restored = DemoApp::new();
    for args in &journal {
        cli::run_command(&mut restored, args);
    }

    for read in ["show-characteristics", "show-impact q-0013 upstream"] {
        assert_eq!(
            run_ok(&mut original, read),
            run_ok(&mut restored, read),
            "{read}"
        );
    }
}

#[test]
fn characteristics_commands_report_usage_errors_without_changing_anything() {
    let mut app = DemoApp::new();

    for line in [
        "define-level OnlyName",
        "add-subject OnlyName",
        "define-characteristic",
        "assign-characteristic q-0001",
        "record-value q-0001",
        "add-dependency q-0001 q-0002",
        "show-impact q-0001",
    ] {
        assert_eq!(
            run_line(&mut app, line).exit_code,
            cli::USAGE_EXIT_CODE,
            "{line}"
        );
    }
    assert!(run_rejected(
        &mut app,
        "define-characteristic X --kind=thing --value-space=boolean"
    )
    .contains("not allowed"));
    assert!(
        run_rejected(&mut app, "define-characteristic X --kind=system")
            .contains("--value-space is required")
    );
    assert!(run_rejected(
        &mut app,
        "define-characteristic X --kind=system --value-space=boolean --bogus=1"
    )
    .contains("unknown option --bogus"));
    assert_eq!(app.object_count(), 0);
}

#[test]
fn ending_an_assignment_keeps_its_history_and_allows_a_new_one() {
    let mut app = quality_app();
    assert!(run_ok(&mut app, "show-characteristics")
        .contains("q-0012 [Water temperature @ Quench step] has no value recorded"));

    let ended = run_ok(&mut app, r#"end-assignment q-0012 --reason="line retired""#);
    assert!(ended.contains("ended q-0012"));

    let outline = run_ok(&mut app, "show-characteristics");
    assert!(
        outline.contains("q-0012 Water temperature"),
        "an ended assignment stays visible"
    );
    assert!(outline.contains("ENDED "));
    assert!(outline.contains("line retired"));
    assert!(
        !outline.contains("q-0012 [Water temperature @ Quench step] has no value recorded"),
        "findings ignore ended assignments"
    );

    assert!(run_rejected(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=g"
    )
    .contains("ended at"));
    assert!(
        run_rejected(&mut app, "add-dependency q-0012 q-0013 influences")
            .contains("a dependency needs active assignments")
    );
    assert!(
        run_rejected(&mut app, r#"end-assignment q-0012 --reason="again""#)
            .contains("already ended")
    );
    assert!(run_rejected(&mut app, "end-assignment q-0013").contains("--reason is required"));
    assert!(
        run_rejected(&mut app, r#"end-assignment q-0004 --reason="x""#)
            .contains("is not a quality.assignment")
    );

    // The same characteristic can be assigned again once the old assignment ended.
    let again = run_ok(
        &mut app,
        "assign-characteristic q-0008 q-0006 --role=controlled",
    );
    assert!(again.contains("created quality.assignment q-0015"));
    assert!(run_rejected(
        &mut app,
        "assign-characteristic q-0008 q-0006 --role=controlled"
    )
    .contains("already assigned"));

    let events = run_ok(&mut app, "query-events q-0012");
    assert!(events.contains("operation: quality.assignment.ended"));
    assert!(events.contains("operation: quality.assignment.created"));
}

#[test]
fn characteristics_export_is_graphviz_with_nested_clusters_and_styled_edges() {
    let mut app = quality_app();
    run_ok(
        &mut app,
        r#"record-value q-0013 58 --basis=assessed --reference="visual scale" --assessor=Ana --rationale=eyeballed"#,
    );
    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=thermocouple",
    );
    run_ok(&mut app, "add-dependency q-0012 q-0013 influences --evidence=experimentally_validated --direction=negative");
    run_ok(&mut app, "add-dependency q-0011 q-0013 constrains");
    run_ok(
        &mut app,
        "add-dependency q-0014 q-0012 influences --evidence=statistically_observed",
    );
    run_ok(&mut app, r#"end-assignment q-0011 --reason="superseded""#);

    let dot = run_ok(&mut app, "export-characteristics");

    assert!(dot.starts_with("digraph characteristics {\n"));
    assert!(dot.ends_with("}\n\n") || dot.ends_with("}\n"));
    assert_eq!(dot.matches('{').count(), dot.matches('}').count());
    let line = dot.find("subgraph \"cluster_q_0004\"").unwrap();
    let process = dot.find("subgraph \"cluster_q_0005\"").unwrap();
    let step = dot.find("subgraph \"cluster_q_0006\"").unwrap();
    assert!(
        line < process && process < step,
        "clusters nest by structure"
    );
    assert!(dot.contains("label=\"Quench step (Step)\""));
    assert!(dot.contains("\"q-0013\" [label=\"Part hardness\\nrequired\\n58 (subjective)\", style=dashed, penwidth=2];"));
    assert!(
        dot.contains("color=gray, fontcolor=gray"),
        "ended assignment is grey"
    );
    assert!(dot.contains("\"q-0012\" -> \"q-0013\" [label=\"influences\\nexperimentally_validated\\nnegative\", style=solid, arrowhead=tee];"));
    assert!(dot.contains("[label=\"constrains\\nhypothesized\", style=dotted];"));
    assert!(dot.contains("[label=\"influences\\nstatistically_observed\", style=dashed];"));
}

#[test]
fn characteristics_export_escapes_names_and_is_deterministic() {
    let mut app = DemoApp::new();
    run_ok(&mut app, "define-level System 1");
    run_ok(&mut app, "add-subject Plant System");
    app.define_characteristic(
        "He said \"stop\"",
        &[
            "--kind=system".to_owned(),
            "--value-space=boolean".to_owned(),
        ],
    )
    .unwrap();
    run_ok(&mut app, "assign-characteristic q-0003 q-0002");

    let first = run_ok(&mut app, "export-characteristics");
    let second = run_ok(&mut app, "export-characteristics");

    assert_eq!(first, second);
    assert!(first.contains("He said \\\"stop\\\""));
    assert!(!first.contains("He said \"stop\""));
}

#[test]
fn transaction_chain_follows_prior_references_back_and_forward() {
    let mut app = DemoApp::new();
    run_ok(&mut app, "register-asset");
    run_ok(&mut app, "record-calibration");
    run_ok(&mut app, "transition-asset asset-0001 draft");
    run_ok(&mut app, "transition-asset asset-0001 under_review");
    // txn-0001 registration, txn-0002 calibration (prior txn-0001),
    // txn-0003 process entry (no prior), txn-0004 process step (prior txn-0003)

    let back = run_ok(&mut app, "show-chain txn-0002 back");
    assert!(back.contains("depth 0  txn-0002  level-2  asset.calibration.accepted"));
    assert!(back.contains("depth 1  txn-0001  level-1  asset.register"));

    let forward = run_ok(&mut app, "show-chain txn-0001 forward");
    assert!(forward.contains("depth 0  txn-0001"));
    assert!(forward.contains("depth 1  txn-0002"));
    assert!(
        !forward.contains("txn-0003"),
        "a separate chain is not followed"
    );

    let process = run_ok(&mut app, "show-chain txn-0004 back");
    assert!(process.contains("depth 1  txn-0003"));
    assert!(!process.contains("txn-0001"));
    assert!(process.contains("process.asset.review.transition.submit_for_review"));

    let shallow = run_ok(&mut app, "show-chain txn-0004 back 1");
    assert!(shallow.contains("txn-0003"));
}

#[test]
fn transaction_chain_follows_every_update_of_a_characteristic_object() {
    let mut app = quality_app();
    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=thermocouple",
    );
    run_ok(&mut app, "end-assignment q-0012 --reason=retired");

    let creation = app_creation_transaction(&mut app, "q-0012");
    let forward = run_ok(&mut app, &format!("show-chain {creation} forward"));

    assert!(forward.contains("quality.value.recorded"));
    assert!(forward.contains("quality.assignment.ended"));
    assert_eq!(
        forward.matches("  depth 1  ").count(),
        2,
        "both updates chain to the creation"
    );
}

fn app_creation_transaction(app: &mut DemoApp, object_id: &str) -> String {
    let transactions = run_ok(app, &format!("query-transactions {object_id}"));
    let created = transactions
        .lines()
        .skip_while(|line| !line.trim_start().starts_with("txn-"))
        .collect::<Vec<_>>();
    // The first transaction listed for the object is its creation (append order).
    created[0].split_whitespace().next().unwrap().to_owned()
}

#[test]
fn transaction_chain_rejects_unknown_ids_and_bad_arguments() {
    let mut app = DemoApp::new();
    run_ok(&mut app, "register-asset");

    assert!(run_rejected(&mut app, "show-chain txn-9999 back").contains("not a known transaction"));
    assert!(run_rejected(&mut app, "show-chain txn-0001 sideways").contains("back or forward"));
    assert!(run_rejected(&mut app, "show-chain txn-0001 back 0").contains("positive whole number"));
    assert_eq!(
        run_line(&mut app, "show-chain txn-0001").exit_code,
        cli::USAGE_EXIT_CODE
    );
    assert!(run_ok(&mut app, "show-chain txn-0001 back").contains("depth 0  txn-0001"));
}

#[test]
fn a_stale_shell_refuses_state_changing_commands_after_another_process_wrote_the_journal() {
    let path = temp_journal_path("stale");
    let _ = std::fs::remove_file(&path);
    let shell_journal = journal::Journal::at(path.clone());
    let mut app = DemoApp::new();
    session::replay_journal(&mut app, &shell_journal).unwrap();

    // Another process registers an asset while the shell is open.
    journal::Journal::at(path.clone())
        .append(&command(&["register-asset"]))
        .unwrap();

    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = session::run_shell(
        &mut app,
        &shell_journal,
        std::io::Cursor::new("query-assets\nregister-asset\nquery-assets\n".to_owned()),
        &mut out,
        &mut err,
        false,
    );

    assert_eq!(code, session::JOURNAL_FAILURE_EXIT_CODE);
    let out = String::from_utf8(out).unwrap();
    assert!(
        out.contains("items (0):"),
        "reading stale state is allowed: {out}"
    );
    assert!(String::from_utf8(err)
        .unwrap()
        .contains("changed by another process"));
    assert_eq!(app.object_count(), 0, "the refused command did not run");
    assert_eq!(shell_journal.load().unwrap().len(), 1, "and wrote nothing");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_fresh_start_after_another_process_wrote_the_journal_sees_its_state() {
    let path = temp_journal_path("fresh-after-other");
    let _ = std::fs::remove_file(&path);
    journal::Journal::at(path.clone())
        .append(&command(&["register-asset"]))
        .unwrap();

    let journal = journal::Journal::at(path.clone());
    let mut app = DemoApp::new();
    session::replay_journal(&mut app, &journal).unwrap();
    let recorded = session::run_recorded(&mut app, &journal, &command(&["register-asset"]));

    assert_eq!(recorded.output.exit_code, 0);
    assert!(recorded.journal_error.is_none());
    assert!(recorded
        .output
        .stdout
        .contains("created_object_id: asset-0002"));
    assert_eq!(journal.load().unwrap().len(), 2);
    let _ = std::fs::remove_file(&path);
}

// quality_app() records 14 history entries: levels 1-3, subjects 4-6, characteristics
// 7-10 and assignments 11-14, one snapshot per command, in that order.

fn history_lines(app: &mut DemoApp, command: &str) -> Vec<String> {
    run_ok(app, command)
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_state_changing_command_adds_one_snapshot_and_failures_add_none() {
    let mut app = quality_app();
    assert_eq!(history_lines(&mut app, "history").len(), 14);
    assert_eq!(history_lines(&mut app, "history q-0012").len(), 1);

    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=thermocouple",
    );
    run_rejected(
        &mut app,
        "record-value q-0012 hot --basis=measured --reference=gauge",
    );
    run_rejected(&mut app, "assign-characteristic q-0007 q-0005");

    let lines = history_lines(&mut app, "history q-0012");
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[1].contains("v2") && lines[1].contains("record-value"));
    assert!(
        lines[1].contains("txn-"),
        "the snapshot is linked to its transaction"
    );
    assert_eq!(history_lines(&mut app, "history").len(), 15);
    assert_eq!(
        run_ok(&mut app, "history q-9999").trim_end(),
        "History\n  no entries"
    );
}

#[test]
fn asset_changes_are_in_the_history_too() {
    let mut app = DemoApp::new();
    run_ok(&mut app, "register-asset");
    run_ok(&mut app, "record-calibration");
    run_ok(&mut app, "transition-asset asset-0001 draft");

    assert_eq!(history_lines(&mut app, "history asset-0001").len(), 3);
    assert!(run_ok(&mut app, "show-state asset-0001 1").contains("status: registered"));
    assert!(run_ok(&mut app, "show-state asset-0001 2").contains("status: in_service"));
    let third = run_ok(&mut app, "show-state asset-0001 3");
    assert!(third.contains("process.asset.review.current_node: draft"));
    assert!(!run_ok(&mut app, "show-state asset-0001 2").contains("process.asset.review"));
}

#[test]
fn a_past_state_can_be_recalled_by_position_or_by_transaction() {
    let mut app = quality_app();
    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=thermocouple",
    );
    run_ok(
        &mut app,
        "record-value q-0012 26 --basis=measured --reference=thermocouple",
    );

    assert!(!run_ok(&mut app, "show-state q-0012 14").contains("value:"));
    assert!(run_ok(&mut app, "show-state q-0012 15").contains("value: 24"));
    assert!(run_ok(&mut app, "show-state q-0012 16").contains("value: 26"));
    assert!(
        run_ok(&mut app, "show-state q-0012 16").contains("State of q-0012 at history position 16")
    );

    let lines = history_lines(&mut app, "history q-0012");
    let transaction = lines[1].split_whitespace().last().unwrap().to_owned();
    assert!(run_ok(&mut app, &format!("show-state q-0012 {transaction}")).contains("value: 24"));

    assert!(run_rejected(&mut app, "show-state q-0014 5")
        .contains("did not exist at history position 5"));
    assert!(run_rejected(&mut app, "show-state q-9999 14").contains("did not exist"));
    assert!(run_rejected(&mut app, "show-state q-0012 999").contains("beyond the recorded history"));
    assert!(
        run_rejected(&mut app, "show-state q-0012 txn-9999").contains("neither a history position")
    );
}

#[test]
fn diagrams_and_impact_can_be_viewed_as_they_were() {
    let mut app = quality_app();
    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=thermocouple",
    );
    run_ok(&mut app, "add-dependency q-0012 q-0013 influences");
    run_ok(&mut app, "end-assignment q-0011 --reason=retired");

    let now = run_ok(&mut app, "show-characteristics");
    assert!(now.contains("value: 24 C (measured: thermocouple)"));
    assert!(now.contains("ENDED"));
    assert!(now.contains("--influences/hypothesized/unspecified-->"));

    let then = run_ok(&mut app, "show-characteristics --as-of=14");
    assert!(then.starts_with("State as of 14 (history position 14)\n"));
    assert!(then.contains("q-0012 Water temperature"));
    assert!(!then.contains("value: 24"), "the value did not exist yet");
    assert!(!then.contains("ENDED"));
    assert!(!then.contains("--influences"), "nor did the dependency");

    let early = run_ok(&mut app, "show-characteristics --as-of=6");
    assert!(early.contains("q-0004 Cooling line"));
    assert!(
        !early.contains("q-0012"),
        "no characteristics were assigned yet"
    );

    let empty = run_ok(&mut app, "show-characteristics --as-of=0");
    assert!(empty.contains("no subjects yet"));

    let before = run_ok(&mut app, "show-impact q-0013 upstream --as-of=15");
    let after = run_ok(&mut app, "show-impact q-0013 upstream");
    assert!(before.contains("State as of 15"));
    assert!(before.contains("nothing reached"), "{before}");
    assert!(after.contains("q-0012"));
    assert!(run_rejected(&mut app, "show-characteristics --as-of=999").contains("beyond"));
    assert_eq!(
        run_line(&mut app, "show-characteristics --as-of=").exit_code,
        cli::USAGE_EXIT_CODE
    );
    assert_eq!(
        run_line(&mut app, "show-characteristics a b").exit_code,
        cli::USAGE_EXIT_CODE
    );
}

#[test]
fn compare_lists_what_changed_between_two_points() {
    let mut app = quality_app();
    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=thermocouple",
    );
    run_ok(
        &mut app,
        "record-value q-0012 26 --basis=measured --reference=thermocouple",
    );

    let changes = run_ok(&mut app, "compare 14 16");
    assert!(changes.starts_with("Changes from position 14 to 16\n"));
    assert!(changes.contains("changed q-0012 quality.assignment v1 -> v3"));
    assert!(changes.contains("value: (none) -> 26"));
    assert!(changes.contains("value_basis: (none) -> measured"));
    assert!(!changes.contains("[en]"), "language tags are not shown");

    let created = run_ok(&mut app, "compare 4 6");
    assert!(created.contains("created q-0005 quality.subject (v1)"));
    assert!(created.contains("created q-0006"));
    assert!(
        created.contains("+ relation part-of -> q-0005"),
        "{created}"
    );
    assert!(
        !created.contains("created q-0004"),
        "q-0004 already existed at position 4"
    );

    assert!(run_ok(&mut app, "compare 16 16").contains("no changes"));
    assert!(run_rejected(&mut app, "compare 16 14").contains("cannot compare backwards"));
    assert_eq!(
        run_line(&mut app, "compare 1").exit_code,
        cli::USAGE_EXIT_CODE
    );
}

#[test]
fn value_history_shows_how_an_assignment_developed_and_keeps_subjective_values_marked() {
    let mut app = quality_app();
    assert!(run_ok(&mut app, "value-history q-0012").contains("no value recorded yet"));
    run_ok(
        &mut app,
        r#"record-value q-0012 31 --basis=assessed --reference="1-5 scale" --assessor="QA lead" --rationale="gauge missing""#,
    );
    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=thermocouple",
    );
    run_ok(
        &mut app,
        r#"end-assignment q-0012 --reason="sensor replaced""#,
    );

    let history = run_ok(&mut app, "value-history q-0012");

    assert!(history.starts_with("Value history of q-0012 [Water temperature @ Quench step]\n"));
    let first = history.find("value 31").unwrap();
    let second = history.find("value 24 (measured: thermocouple)").unwrap();
    assert!(first < second);
    assert!(history.contains("[subjective, assessor QA lead, rationale: gauge missing]"));
    assert_eq!(
        history.matches("subjective").count(),
        1,
        "only the assessed value is subjective"
    );
    assert!(history.contains("ENDED "));
    assert!(run_rejected(&mut app, "value-history q-0004").contains("is not a quality.assignment"));
    assert_eq!(
        run_line(&mut app, "value-history").exit_code,
        cli::USAGE_EXIT_CODE
    );
}

#[test]
fn evaluation_counts_evidence_now_and_as_a_change_between_two_points() {
    let mut app = quality_app();
    run_ok(&mut app, "define-characteristic Critical --kind=product --value-space=quantitative --significance=critical");
    run_ok(&mut app, "assign-characteristic q-0015 q-0006");
    run_ok(
        &mut app,
        r#"record-value q-0016 5 --basis=assessed --reference=scale --assessor=A --rationale=r"#,
    );
    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=thermocouple",
    );

    let now = run_ok(&mut app, "show-evaluation");
    assert!(now.contains("state: current"));
    assert!(now.contains("assignments active: 5"));
    assert!(now.contains("active, measured value: 1"));
    assert!(now.contains("active, subjective (assessed) value: 1"));
    assert!(now.contains("safety or critical, subjective value only: 1"));

    let change = run_ok(&mut app, "show-evaluation --as-of=18 --vs=16");
    assert!(change.contains("from: as of 16   to: as of 18"));
    assert!(
        change.contains("active, subjective (assessed) value: 0 -> 1 (+1)"),
        "{change}"
    );
    assert!(change.contains("active, measured value: 0 -> 1 (+1)"));
    assert!(change.contains("safety or critical, subjective value only: 0 -> 1 (+1)"));

    let later = run_ok(&mut app, "show-evaluation --vs=17");
    assert!(later.contains("active, measured value: 0 -> 1 (+1)"));
    assert_eq!(
        run_line(&mut app, "show-evaluation extra").exit_code,
        cli::USAGE_EXIT_CODE
    );
    assert_eq!(
        run_line(&mut app, "show-evaluation --as-of=1 --as-of=2").exit_code,
        cli::USAGE_EXIT_CODE
    );
}

#[test]
fn exported_history_is_tab_separated_rows_with_one_row_per_property_and_relation() {
    let mut app = quality_app();
    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=thermocouple",
    );

    let export = run_ok(&mut app, "export-history");

    let mut lines = export.lines();
    assert_eq!(
        lines.next().unwrap(),
        "position\tcause\ttransaction\tobject_id\tobject_type\tversion\tlifecycle_state\tkind\tname\tvalue"
    );
    let rows = lines.collect::<Vec<_>>();
    assert!(
        rows.iter().all(|row| row.split('\t').count() == 10),
        "every row has ten columns"
    );
    assert!(rows
        .iter()
        .any(|row| row.ends_with("\tproperty\tvalue\t24")));
    assert!(rows
        .iter()
        .any(|row| row.contains("\tquality.subject@1\t1\tactive\trelation\tpart-of\tq-0004")));
    assert!(rows
        .iter()
        .any(|row| row.starts_with("15\trecord-value\ttxn-")));
    assert_eq!(
        export,
        run_ok(&mut app, "export-history"),
        "the export is deterministic"
    );
}

#[test]
fn history_is_rebuilt_exactly_from_the_journal() {
    let mut original = DemoApp::new();
    let mut journal = Vec::new();
    let mut script = QUALITY_SCENARIO
        .lines()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    script.extend([
        "register-asset".to_owned(),
        "record-calibration".to_owned(),
        "record-value q-0012 24 --basis=measured --reference=thermocouple".to_owned(),
        "record-value q-0012 hot --basis=measured --reference=x".to_owned(),
        "end-assignment q-0011 --reason=retired".to_owned(),
    ]);
    for line in &script {
        let args = cli::split_command_line(line).unwrap();
        let output = cli::run_command(&mut original, &args);
        if cli::is_mutating(&args[0]) && output.exit_code != cli::USAGE_EXIT_CODE {
            journal.push(args);
        }
    }
    let mut restored = DemoApp::new();
    for args in &journal {
        cli::run_command(&mut restored, args);
    }

    for read in [
        "export-history",
        "history",
        "compare 1 18",
        "show-evaluation --vs=14",
    ] {
        assert_eq!(
            run_ok(&mut original, read),
            run_ok(&mut restored, read),
            "{read}"
        );
    }
}

#[test]
fn the_history_library_refuses_a_snapshot_that_is_not_newer() {
    let mut app = DemoApp::new();
    run_ok(&mut app, "register-asset");
    let record = app.read_asset(&ObjectId::new("asset-0001")).unwrap();
    let mut history = crate::history::History::new();

    assert_eq!(history.record("first", None, record.clone()), Ok(1));
    assert!(history
        .record("again", None, record.clone())
        .unwrap_err()
        .contains("is not newer"));
    assert_eq!(history.last_position(), 1);
    assert_eq!(history.latest_version(&record.id), Some(record.version));
    assert_eq!(history.state_at(0).len(), 0);
    assert_eq!(history.state_at(1), vec![record.clone()]);
    assert_eq!(history.object_at(&record.id, 1), Some(&record));
    assert_eq!(history.position_of_transaction("nope"), None);
    assert!(history.changes_between(1, 0).is_err());
}

#[test]
fn only_a_snapshot_source_answers_point_in_time_queries() {
    let store = DemoObjectAndTransactionStore::default();
    let object_runtime = ObjectRuntime::new(store, DeterministicObjectIds::new("asset"));
    register_object_metadata(&object_runtime).unwrap();
    let live = ObjectRuntimeQuerySource::new(
        QuerySourceRef::new("object-runtime.asset"),
        asset_object_type_ref(),
        object_runtime.clone(),
    );
    let past = ObjectRuntimeQuerySource::new(
        QuerySourceRef::new("object-runtime.asset"),
        asset_object_type_ref(),
        object_runtime,
    )
    .as_of_snapshot(Vec::new());
    let request = |query: QueryDefinition| QueryExecutionRequest {
        query,
        caller_context: QueryCallerPermissionContext::new("demo-operator"),
        result_id: QueryResultId::new("test-point-in-time"),
        pagination: Pagination::unpaginated(),
    };
    let point_in_time = || {
        QueryDefinition::new(
            QuerySourceRef::new("object-runtime.asset"),
            TemporalScope::PointInTime { at: "1".to_owned() },
            None,
            PartialResultPolicy::AllowIncomplete,
            PresentationType::RecordSet,
        )
    };
    let authorization =
        demo_query_security_engine("object-runtime.asset", ASSET_OBJECT_TYPE_NAME, []).unwrap();

    let refused =
        QueryEngine::new().execute_one_shot(&live, &authorization, request(point_in_time()));
    assert!(matches!(
        refused,
        Err(open_eqms_query_engine::QueryEngineError::UnsupportedCapability { .. })
    ));
    assert!(QueryEngine::new()
        .execute_one_shot(&past, &authorization, request(point_in_time()))
        .is_ok());
}

#[test]
fn application_layers_do_not_bypass_runtime_engine_apis() {
    let app_layer_sources = [
        ("asset_model.rs", include_str!("asset_model.rs")),
        ("authorization.rs", include_str!("authorization.rs")),
        ("brand.rs", include_str!("brand.rs")),
        ("cli.rs", include_str!("cli.rs")),
        ("clock.rs", include_str!("clock.rs")),
        ("crypto.rs", include_str!("crypto.rs")),
        (
            "event_query_adapter.rs",
            include_str!("event_query_adapter.rs"),
        ),
        ("ids.rs", include_str!("ids.rs")),
        ("journal.rs", include_str!("journal.rs")),
        (
            "measurement_query_adapter.rs",
            include_str!("measurement_query_adapter.rs"),
        ),
        (
            "scenario/statistics.rs",
            include_str!("scenario/statistics.rs"),
        ),
        ("history.rs", include_str!("history.rs")),
        (
            "scenario/history_view.rs",
            include_str!("scenario/history_view.rs"),
        ),
        ("main.rs", include_str!("main.rs")),
        ("lib.rs", include_str!("lib.rs")),
        ("outcome.rs", include_str!("outcome.rs")),
        ("presentation.rs", include_str!("presentation.rs")),
        ("quality_model.rs", include_str!("quality_model.rs")),
        (
            "scenario/characteristics.rs",
            include_str!("scenario/characteristics.rs"),
        ),
        (
            "scenario/characteristics/easy.rs",
            include_str!("scenario/characteristics/easy.rs"),
        ),
        (
            "scenario/characteristics/control_plan.rs",
            include_str!("scenario/characteristics/control_plan.rs"),
        ),
        (
            "scenario/characteristics/fmea.rs",
            include_str!("scenario/characteristics/fmea.rs"),
        ),
        ("fmea_model.rs", include_str!("fmea_model.rs")),
        ("icons.rs", include_str!("icons.rs")),
        ("spc_model.rs", include_str!("spc_model.rs")),
        ("msa_model.rs", include_str!("msa_model.rs")),
        ("kpi_model.rs", include_str!("kpi_model.rs")),
        (
            "scenario/characteristics/easy_areas.rs",
            include_str!("scenario/characteristics/easy_areas.rs"),
        ),
        (
            "scenario/characteristics/kpi.rs",
            include_str!("scenario/characteristics/kpi.rs"),
        ),
        (
            "scenario/characteristics/pages/kpi.rs",
            include_str!("scenario/characteristics/pages/kpi.rs"),
        ),
        ("activity_model.rs", include_str!("activity_model.rs")),
        (
            "scenario/characteristics/activity.rs",
            include_str!("scenario/characteristics/activity.rs"),
        ),
        (
            "scenario/characteristics/pages/activity.rs",
            include_str!("scenario/characteristics/pages/activity.rs"),
        ),
        ("claims_model.rs", include_str!("claims_model.rs")),
        (
            "scenario/characteristics/claims.rs",
            include_str!("scenario/characteristics/claims.rs"),
        ),
        (
            "scenario/characteristics/pages/claims.rs",
            include_str!("scenario/characteristics/pages/claims.rs"),
        ),
        ("operations_model.rs", include_str!("operations_model.rs")),
        (
            "scenario/characteristics/operations.rs",
            include_str!("scenario/characteristics/operations.rs"),
        ),
        (
            "scenario/characteristics/pages/operations.rs",
            include_str!("scenario/characteristics/pages/operations.rs"),
        ),
        (
            "scenario/characteristics/msa.rs",
            include_str!("scenario/characteristics/msa.rs"),
        ),
        (
            "scenario/characteristics/pages/msa.rs",
            include_str!("scenario/characteristics/pages/msa.rs"),
        ),
        (
            "scenario/characteristics/pages/spc.rs",
            include_str!("scenario/characteristics/pages/spc.rs"),
        ),
        (
            "scenario/characteristics/pages/fmea.rs",
            include_str!("scenario/characteristics/pages/fmea.rs"),
        ),
        ("eight_d_model.rs", include_str!("eight_d_model.rs")),
        ("instruction_model.rs", include_str!("instruction_model.rs")),
        (
            "scenario/characteristics/instructions.rs",
            include_str!("scenario/characteristics/instructions.rs"),
        ),
        (
            "scenario/characteristics/pages/documents.rs",
            include_str!("scenario/characteristics/pages/documents.rs"),
        ),
        ("evidence_model.rs", include_str!("evidence_model.rs")),
        (
            "scenario/characteristics/evidence.rs",
            include_str!("scenario/characteristics/evidence.rs"),
        ),
        (
            "scenario/characteristics/pages/evidence.rs",
            include_str!("scenario/characteristics/pages/evidence.rs"),
        ),
        ("view_model.rs", include_str!("view_model.rs")),
        (
            "scenario/characteristics/pages.rs",
            include_str!("scenario/characteristics/pages.rs"),
        ),
        (
            "scenario/characteristics/pages/elements.rs",
            include_str!("scenario/characteristics/pages/elements.rs"),
        ),
        (
            "scenario/characteristics/pages/controls.rs",
            include_str!("scenario/characteristics/pages/controls.rs"),
        ),
        (
            "scenario/characteristics/pages/command_center.rs",
            include_str!("scenario/characteristics/pages/command_center.rs"),
        ),
        (
            "scenario/characteristics/pages/process_flow.rs",
            include_str!("scenario/characteristics/pages/process_flow.rs"),
        ),
        (
            "scenario/characteristics/pages/problem_solving.rs",
            include_str!("scenario/characteristics/pages/problem_solving.rs"),
        ),
        (
            "scenario/characteristics/pages/insights.rs",
            include_str!("scenario/characteristics/pages/insights.rs"),
        ),
        (
            "scenario/characteristics/workspace.rs",
            include_str!("scenario/characteristics/workspace.rs"),
        ),
        (
            "scenario/characteristics/eight_d.rs",
            include_str!("scenario/characteristics/eight_d.rs"),
        ),
        ("query_adapter.rs", include_str!("query_adapter.rs")),
        ("scenario.rs", include_str!("scenario.rs")),
        ("session.rs", include_str!("session.rs")),
        (
            "transaction_query_adapter.rs",
            include_str!("transaction_query_adapter.rs"),
        ),
    ];

    for (file_name, source) in app_layer_sources {
        for forbidden in [
            "ObjectRecord::new",
            "EventRecord::new",
            "TransactionRecord::new",
            "inner.",
            "lock_object",
            "lock_event",
            "lock_transaction",
            ".objects",
        ] {
            assert!(
                !source.contains(forbidden),
                "{file_name} bypasses an engine boundary with {forbidden}"
            );
        }
    }

    // query_adapter.rs is the one app-layer file authorized to depend on
    // open-eqms-query-engine; it must still only ever reach Object Runtime
    // through its public API (visit_all_objects / get_object_type), never
    // through the storage provider underneath it.
    let query_adapter_source = include_str!("query_adapter.rs");
    assert!(query_adapter_source.contains("visit_all_objects"));
    assert!(query_adapter_source.contains("get_object_type"));
    assert!(!query_adapter_source.contains("StorageProvider"));

    let event_adapter_source = include_str!("event_query_adapter.rs");
    assert!(event_adapter_source.contains("read_sequence_range"));
    assert!(event_adapter_source.contains("get_event_type"));
    assert!(!event_adapter_source.contains("StorageProvider"));

    let transaction_adapter_source = include_str!("transaction_query_adapter.rs");
    assert!(transaction_adapter_source.contains("read_append_index_range"));
    assert!(!transaction_adapter_source.contains("TransactionStore"));
    assert!(!transaction_adapter_source.contains("StorageProvider"));

    let storage_source = include_str!("storage.rs");
    assert!(storage_source.contains("impl ObjectStorageProvider"));
    assert!(storage_source.contains("impl EventStorageProvider"));
    assert!(storage_source.contains("impl TransactionStore"));
}

#[test]
fn statistics_are_query_engine_aggregates_of_recorded_values() {
    let mut empty = DemoApp::new();
    assert!(run_ok(&mut empty, "show-statistics").contains("no values recorded yet"));

    let mut app = quality_app();
    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=tc-1",
    );
    run_ok(
        &mut app,
        "record-value q-0012 26.5 --basis=measured --reference=tc-1",
    );
    run_ok(
        &mut app,
        r#"record-value q-0012 31 --basis=assessed --reference=scale --assessor=QA --rationale="no gauge""#,
    );
    // An ordinal value that looks like a number is not a measurement of a quantity.
    run_ok(
        &mut app,
        r#"record-value q-0014 3 --basis=assessed --reference="1-5 scale" --assessor=QA --rationale=interview"#,
    );
    // A rejected value leaves no trace in the statistics.
    run_rejected(
        &mut app,
        "record-value q-0012 warm --basis=measured --reference=tc-1",
    );

    let statistics = run_ok(&mut app, "show-statistics");

    assert!(statistics.contains(
        "q-0012 Water temperature @ Quench step: 3 value(s); numeric 2: min 24 max 26.5 mean 25.25; assessed (subjective) 1; requirement: 20-30 C"
    ));
    assert!(statistics
        .contains("q-0014 Operator competence @ Quench step: 1 value(s); assessed (subjective) 1"));
    assert!(!statistics.contains("q-0011"), "no values, no line");
    assert_eq!(statistics, run_ok(&mut app, "show-statistics"));
}

#[test]
fn statistics_can_be_read_as_of_an_earlier_point() {
    let mut app = quality_app();
    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=tc-1",
    );
    let history = run_ok(&mut app, "history q-0012");
    let point = history
        .lines()
        .filter_map(|line| line.split_whitespace().last())
        .next_back()
        .unwrap()
        .to_owned();
    run_ok(
        &mut app,
        "record-value q-0012 28 --basis=measured --reference=tc-1",
    );

    let then = run_ok(&mut app, &format!("show-statistics --as-of={point}"));
    let now = run_ok(&mut app, "show-statistics");

    assert!(then.starts_with(&format!("State as of {point}")));
    assert!(then.contains("1 value(s); numeric 1: min 24 max 24 mean 24"));
    assert!(now.contains("2 value(s); numeric 2: min 24 max 28 mean 26"));
    assert!(run_rejected(&mut app, "show-statistics --as-of=9999").contains("beyond"));
    assert_eq!(
        run_line(&mut app, "show-statistics q-0012").exit_code,
        cli::USAGE_EXIT_CODE
    );
}

#[test]
fn demo_stores_pass_the_runtime_storage_conformance_suites() {
    use crate::storage::{DemoEventStore, DemoObjectAndTransactionStore};
    open_eqms_event_engine::conformance::run_all(DemoEventStore::default);
    open_eqms_object_runtime::conformance::run_all(DemoObjectAndTransactionStore::default);
    open_eqms_object_runtime::conformance::run_unit_of_work(DemoObjectAndTransactionStore::default);
    open_eqms_transaction_engine::conformance::run_all(DemoObjectAndTransactionStore::default);
    open_eqms_process_engine::conformance::run_all(DemoObjectAndTransactionStore::default);
}

/// Known defect (work log, open decision 15): the demo store hashes the Debug text of the
/// record, not SPEC-003 Canonical Transaction Content, so its Level 2+ hashes differ from
/// the specification. Every other field already matches. Fixing it needs the Transaction
/// Engine to make its canonical finalization public. Run with `--ignored` to see the gap.
#[test]
#[ignore = "demo store hashes Debug text, not SPEC-003 canonical content (open decision 15)"]
fn demo_transaction_store_hashes_canonical_transaction_content() {
    open_eqms_transaction_engine::conformance::run_canonical_hash(
        crate::storage::DemoObjectAndTransactionStore::default,
    );
}

#[test]
fn control_plan_lists_controls_per_assignment_and_names_the_gaps() {
    let mut app = quality_app();
    let empty = run_ok(&mut app, "show-control-plan");
    assert!(empty.contains("0 of 4 active assignment(s) have a control"));
    assert!(empty.contains("GAP: 2 legal, safety, special or critical"));

    let created = run_ok(
        &mut app,
        r#"add-control q-0012 --method=spc_chart --technique=thermocouple --sample=1 --frequency=continuous --reaction="stop quench, inform QA""#,
    );
    assert!(created.contains("quality.control q-0015: spc_chart on q-0012"));
    run_ok(
        &mut app,
        r#"add-control q-0012 --method=audit --technique="calibration check" --sample=1 --frequency=weekly --reaction="re-calibrate""#,
    );

    let plan = run_ok(&mut app, "show-control-plan");
    let step = plan.find("  Quench step (q-0006)").unwrap();
    let water = plan
        .find("q-0012 Water temperature [special], requirement: 20-30 C (C)")
        .unwrap();
    let spc = plan
        .find("q-0015 spc_chart: thermocouple, sample 1, continuous; reaction: stop quench, inform QA")
        .unwrap();
    let audit = plan.find("q-0016 audit: calibration check").unwrap();
    assert!(step < water && water < spc && spc < audit);
    assert!(plan.contains("1 of 4 active assignment(s) have a control"));
    assert!(plan.contains("GAP: 1 legal, safety, special or critical characteristic(s) without a control:\n    q-0013 Part hardness [critical] @ Cooling line\n"));
    assert_eq!(plan, run_ok(&mut app, "show-control-plan"), "repeatable");

    let one_subject = run_ok(&mut app, "show-control-plan q-0004");
    assert!(one_subject.contains("q-0013 Part hardness"));
    assert!(!one_subject.contains("Water temperature"));
}

#[test]
fn controls_are_validated_audited_and_follow_the_assignment_lifecycle() {
    let mut app = quality_app();
    let control =
        r#"--technique=gauge --sample=5 --frequency=hourly --reaction="contain, inform QA""#;
    run_ok(
        &mut app,
        &format!("add-control q-0013 --method=spc_chart {control}"),
    );

    assert!(run_rejected(
        &mut app,
        &format!("add-control q-0013 --method=spc_chart {control}")
    )
    .contains("already controlled by q-0015 with method spc_chart"));
    assert!(run_rejected(
        &mut app,
        &format!("add-control q-0013 --method=guessing {control}")
    )
    .contains("--method=guessing is not allowed"));
    assert!(run_rejected(
        &mut app,
        "add-control q-0013 --method=audit --technique=gauge --sample=0 --frequency=daily --reaction=r"
    )
    .contains("--sample must be a whole number above zero"));
    assert!(run_rejected(
        &mut app,
        "add-control q-0013 --method=audit --technique=gauge --sample=1 --frequency=daily"
    )
    .contains("--reaction is required"));
    assert!(run_rejected(
        &mut app,
        &format!("add-control q-0004 --method=audit {control}")
    )
    .contains("is not a quality.assignment"));
    assert_eq!(
        run_line(&mut app, "add-control").exit_code,
        cli::USAGE_EXIT_CODE
    );
    assert!(cli::is_mutating("add-control"));
    assert!(!cli::is_mutating("show-control-plan"));

    let history = run_ok(&mut app, "history q-0015");
    assert!(history.contains("add-control"));
    let before_end = history
        .lines()
        .filter_map(|line| line.split_whitespace().last())
        .next_back()
        .unwrap()
        .to_owned();
    run_ok(
        &mut app,
        r#"end-assignment q-0013 --reason="replaced by new spec""#,
    );
    assert!(run_rejected(
        &mut app,
        &format!("add-control q-0013 --method=audit {control}")
    )
    .contains("only an active assignment can be controlled"));
    assert!(!run_ok(&mut app, "show-control-plan").contains("q-0013"));
    assert!(
        run_ok(&mut app, &format!("show-control-plan --as-of={before_end}"))
            .contains("q-0015 spc_chart: gauge, sample 5, hourly")
    );
}

/// A PFMEA line on the water temperature of the quench step (fixture ids after
/// `quality_app`: control q-0015, failure mode q-0016, cause q-0017, action q-0018).
fn fmea_app() -> DemoApp {
    let mut app = quality_app();
    run_ok(
        &mut app,
        r#"add-control q-0012 --method=spc_chart --technique=thermocouple --sample=1 --frequency=continuous --reaction="stop quench""#,
    );
    run_ok(
        &mut app,
        r#"add-failure-mode q-0012 "Temperature too high" --effect="Soft parts" --effect-level=end --severity=7"#,
    );
    run_ok(
        &mut app,
        r#"add-failure-cause q-0016 "Cooling pump failure" --type=process --occurrence=6 --detection=8 --prevention="Pump maintenance plan""#,
    );
    app
}

#[test]
fn fmea_shows_risk_controls_actions_and_findings_like_the_open_fmea_model() {
    let mut app = fmea_app();

    let first = run_ok(&mut app, "show-fmea");
    assert!(first.contains(
        "FM q-0016 Temperature too high -> end effect: Soft parts (S7)\n        FC q-0017 Cooling pump failure [process]: S7 O6 D8, RPN 336 (Very High), AP H, open\n          prevention: Pump maintenance plan\n          detection: no Control Plan control\n"
    ));
    assert!(first.contains(
        "FINDING: 1 AP H without an action:\n    q-0017 Cooling pump failure (S7 O6 D8)\n"
    ));
    assert!(
        first.contains("FINDING: 1 detection rated better than 10 without a Control Plan control:")
    );
    assert!(first.contains("FINDING: 1 legal, safety, special or critical characteristics not analysed:\n    q-0013 Part hardness [critical] @ Cooling line\n"));

    run_ok(
        &mut app,
        r#"add-action q-0017 "Add flow sensor" --type=process --responsible="Maintenance lead" --due=2026-12-15"#,
    );
    let rated = run_ok(
        &mut app,
        "rate-failure-cause q-0017 --occurrence=3 --detection=4 --detection-control=q-0015",
    );
    assert!(rated.contains(
        "rated q-0017: S7 O3 D4, RPN 84 (Medium), AP L (was S7 O6 D8, RPN 336 (Very High), AP H)"
    ));
    run_ok(&mut app, "rate-failure-cause q-0017 --status=closed");
    let closed_early = run_ok(&mut app, "show-fmea");
    assert!(closed_early.contains("RPN 84 (Medium), AP L, initial RPN 336, closed"));
    assert!(
        closed_early.contains("detection: q-0015 spc_chart (thermocouple, sample 1, continuous)")
    );
    assert!(closed_early.contains(
        "action q-0018 Add flow sensor [process] Maintenance lead, due 2026-12-15: open"
    ));
    assert!(closed_early.contains("FINDING: 1 lines closed while actions are still open:"));
    assert!(!closed_early.contains("AP H without an action"));

    run_ok(&mut app, "set-action-status q-0018 completed");
    let done = run_ok(&mut app, "show-fmea q-0006");
    assert!(!done.contains("FINDING"));
    assert!(done.contains("Action Priority: H 0, M 0, L 1\n  Lines: closed 1\n"));
    assert_eq!(done, run_ok(&mut app, "show-fmea q-0006"), "repeatable");
}

#[test]
fn fmea_inputs_are_validated() {
    let mut app = fmea_app();
    let mode = r#"--effect="Soft parts" --effect-level=end"#;
    assert!(run_rejected(
        &mut app,
        &format!(r#"add-failure-mode q-0012 Other {mode} --severity=11"#)
    )
    .contains("--severity must be a whole number from 1 to 10"));
    assert!(run_rejected(
        &mut app,
        r#"add-failure-mode q-0012 Other --effect=x --severity=5"#
    )
    .contains("--effect-level is required"));
    assert!(run_rejected(
        &mut app,
        &format!(r#"add-failure-mode q-0012 "Temperature too high" {mode} --severity=5"#)
    )
    .contains("already has failure mode"));
    assert!(run_rejected(
        &mut app,
        "add-failure-cause q-0016 Leak --type=weather --occurrence=2 --detection=2"
    )
    .contains("--type=weather is not allowed"));
    assert!(run_rejected(&mut app, r#"add-failure-cause q-0016 "Cooling pump failure" --type=process --occurrence=2 --detection=2"#)
        .contains("already has cause"));
    run_ok(&mut app, "add-control q-0013 --method=audit --technique=hardness --sample=1 --frequency=daily --reaction=hold");
    assert!(run_rejected(
        &mut app,
        "rate-failure-cause q-0017 --detection-control=q-0018"
    )
    .contains("q-0018 controls q-0013, but failure mode q-0016 is on q-0012"));
    assert!(run_rejected(&mut app, "rate-failure-cause q-0017").contains("give at least one of"));
    assert!(run_rejected(
        &mut app,
        "add-action q-0017 Fix --type=process --responsible=me --due=15.12.2026"
    )
    .contains("--due must be a date YYYY-MM-DD"));
    run_ok(
        &mut app,
        "add-action q-0017 Fix --type=process --responsible=me --due=2026-12-15",
    );
    assert!(run_rejected(&mut app, "set-action-status q-0019 done")
        .contains("action status done is not allowed"));
    assert!(run_rejected(&mut app, "set-action-status q-0019 open").contains("already open"));
    run_ok(&mut app, "rate-failure-cause q-0017 --status=closed");
    assert!(run_rejected(
        &mut app,
        "add-action q-0017 Again --type=process --responsible=me --due=2026-12-15"
    )
    .contains("is closed; reopen it"));
    for usage in [
        "add-failure-mode q-0012",
        "add-failure-cause q-0016",
        "rate-failure-cause",
        "add-action q-0017",
        "set-action-status q-0019",
    ] {
        assert_eq!(
            run_line(&mut app, usage).exit_code,
            cli::USAGE_EXIT_CODE,
            "{usage}"
        );
    }
    for command in [
        "add-failure-mode",
        "add-failure-cause",
        "rate-failure-cause",
        "add-action",
        "set-action-status",
    ] {
        assert!(cli::is_mutating(command), "{command}");
    }
    assert!(!cli::is_mutating("show-fmea"));
}

#[test]
fn fmea_can_be_read_as_of_an_earlier_rating() {
    let mut app = fmea_app();
    let history = run_ok(&mut app, "history q-0017");
    let point = history
        .lines()
        .filter_map(|line| line.split_whitespace().last())
        .next_back()
        .unwrap()
        .to_owned();
    run_ok(&mut app, "rate-failure-cause q-0017 --occurrence=2");

    let then = run_ok(&mut app, &format!("show-fmea --as-of={point}"));
    let now = run_ok(&mut app, "show-fmea");
    assert!(then.contains("S7 O6 D8, RPN 336 (Very High), AP H, open"));
    assert!(now.contains("S7 O2 D8, RPN 112 (High), AP M, initial RPN 336, open"));
    assert!(run_ok(&mut app, "history q-0017").contains("rate-failure-cause"));
}

#[test]
fn eight_d_closes_only_after_the_root_cause_is_analysed_and_the_pfmea_updated() {
    // fmea_app: control q-0015, failure mode q-0016, cause q-0017.
    let mut app = fmea_app();
    run_ok(
        &mut app,
        r#"open-8d q-0016 "Soft parts at customer" --owner=QE --team="QE, process""#,
    );
    assert!(
        run_rejected(&mut app, "open-8d q-0016 Again --owner=x --team=y")
            .contains("already has an 8D that is not closed (q-0018)")
    );
    let early = run_rejected(&mut app, "close-8d q-0018");
    assert!(early.contains("D0 (emergency response) is not written"));
    assert!(early.contains("no 5-Why answer recorded"));
    assert!(early.contains("no PFMEA failure cause named as root cause (D4)"));

    for step in ["D0", "D1", "D2", "D3", "D4", "D5", "D6", "D7", "D8"] {
        run_ok(
            &mut app,
            &format!(r#"set-8d-step q-0018 {step} "{step} done""#),
        );
    }
    run_ok(
        &mut app,
        r#"add-8d-analysis q-0018 why "Why soft? Quench too hot""#,
    );
    run_ok(&mut app, r#"add-8d-analysis q-0018 machine "Pump wear""#);
    run_ok(
        &mut app,
        r#"add-8d-analysis q-0018 why "Why too hot? Pump failed""#,
    );
    run_ok(&mut app, "set-8d-root-cause q-0018 q-0017");

    let pending = run_ok(&mut app, "show-8d q-0018");
    assert!(pending.contains("8D q-0018 Soft parts at customer [in_progress]"));
    let why1 = pending.find("why 1: Why soft? Quench too hot").unwrap();
    let why2 = pending.find("why 2: Why too hot? Pump failed").unwrap();
    let machine = pending.find("machine: Pump wear").unwrap();
    assert!(why1 < why2 && why2 < machine, "5-Why in order, then 6M");
    assert!(pending.contains("root cause: q-0017 Cooling pump failure (O6 D8, open)"));
    assert!(pending.contains(
        "before closing (2):\n    PFMEA line q-0017 was not updated after the 8D was opened (D7)\n    PFMEA line q-0017 has no Control Plan detection control (D7)\n"
    ));

    run_ok(
        &mut app,
        "rate-failure-cause q-0017 --occurrence=3 --detection=4 --detection-control=q-0015",
    );
    assert!(run_ok(&mut app, "show-8d q-0018").contains("ready to close"));
    run_ok(&mut app, "close-8d q-0018");
    assert!(run_rejected(&mut app, r#"set-8d-step q-0018 D8 late"#).contains("q-0018 is closed"));
    assert!(run_ok(&mut app, "show-8d")
        .contains("q-0018 Soft parts at customer [closed] on q-0016, owner QE\n"));
    assert!(run_ok(&mut app, "history q-0018").contains("close-8d"));
}

#[test]
fn eight_d_inputs_are_validated() {
    let mut app = fmea_app();
    run_ok(
        &mut app,
        "add-failure-mode q-0013 Brittle --effect=Cracks --effect-level=end --severity=9",
    );
    run_ok(
        &mut app,
        "add-failure-cause q-0018 Overheat --type=process --occurrence=2 --detection=2",
    );
    run_ok(&mut app, "open-8d q-0016 Title --owner=QE --team=T");
    assert!(run_rejected(&mut app, "set-8d-root-cause q-0020 q-0019")
        .contains("q-0019 is a cause of q-0018, but q-0020 is about q-0016"));
    assert!(run_rejected(&mut app, "set-8d-step q-0020 D9 text").contains("step D9 is not allowed"));
    assert!(run_rejected(&mut app, "add-8d-analysis q-0020 luck text")
        .contains("analysis kind luck is not allowed"));
    assert!(
        run_rejected(&mut app, "open-8d q-0017 Title --owner=QE --team=T")
            .contains("is not a quality.failure_mode")
    );
    assert!(run_rejected(&mut app, "open-8d q-0018 Title --team=T").contains("--owner is required"));
    run_ok(&mut app, "set-8d-step q-0020 d2 lower-case-step");
    assert!(run_ok(&mut app, "show-8d q-0020").contains("  D2 lower-case-step\n"));
    for usage in [
        "open-8d q-0016",
        "set-8d-step q-0020 D1",
        "add-8d-analysis q-0020 why",
        "set-8d-root-cause q-0020",
        "close-8d",
        "show-8d a b",
    ] {
        assert_eq!(
            run_line(&mut app, usage).exit_code,
            cli::USAGE_EXIT_CODE,
            "{usage}"
        );
    }
    for command in [
        "open-8d",
        "set-8d-step",
        "add-8d-analysis",
        "set-8d-root-cause",
        "close-8d",
    ] {
        assert!(cli::is_mutating(command), "{command}");
    }
    assert!(!cli::is_mutating("show-8d"));
}

#[test]
fn gui_pages_show_kpis_tables_detail_and_findings_like_the_html_layout() {
    let mut app = fmea_app();
    let pfmea = app.page_fmea(false, None).unwrap();
    assert_eq!(pfmea.tables[0].rows.len(), 1);
    assert_eq!(pfmea.kpis[1].label, "AP High");
    assert_eq!(pfmea.kpis[1].value, "1");
    assert_eq!(
        pfmea.tables[0].rows[0].cells[13],
        crate::view_model::Cell::Pill("H".to_owned(), crate::view_model::Tone::Red)
    );
    assert_eq!(
        pfmea.findings[0].items,
        vec!["q-0017 Cooling pump failure".to_owned()]
    );
    assert_eq!(pfmea.detail.as_ref().unwrap().title, "Selected line q-0017");

    let text = run_ok(&mut app, "page pfmea --select=q-0017");
    // Columns are padded to their widest value; the line is compared without the padding.
    let words = |line: &str| line.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(text.lines().any(|line| words(line)
        == "q-0017 Quench step Water temperature Temperature too high Soft parts 7 Cooling pump failure 6 Pump maintenance plan 8 336 [Very High] [H] [open] 0/0"));
    assert!(text.contains("    Detection control: [not linked]\n"));
    assert!(
        run_rejected(&mut app, "page pfmea --select=q-0001").contains("q-0001 is not a PFMEA line")
    );

    run_ok(
        &mut app,
        r#"open-8d q-0016 "Soft parts" --owner=QE --team=T"#,
    );
    // Home is the M1 command center: KPI signals and a ranked, traceable attention list.
    let home = run_ok(&mut app, "page");
    assert!(home.starts_with("Command center\n"));
    assert!(home.contains("Open quality events: 1 (8D reports need disposition) | High risk lines: 1 (FMEA lines at AP H) | Open actions: 0 (none open)"));
    let attention = |page: &str, id: &str| {
        page.lines()
            .find(|line| line.trim_start().starts_with("[") && line.contains(id))
            .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
    };
    assert_eq!(
        attention(&home, "q-0018").unwrap(),
        "[high] Quality q-0018 Soft parts 8D open page eightd --select=q-0018"
    );
    assert_eq!(
        attention(&home, "q-0017").unwrap(),
        "[high] Risks q-0017 Cooling pump failure AP H (RPN 336), no open action page pfmea --select=q-0017"
    );
    // q-0013 hardness is critical with neither control nor PFMEA: a medium item, listed
    // after the high ones.
    let hardness = home.find("[medium]  Engineering  q-0013").unwrap();
    assert!(home.find("q-0017  Cooling pump failure").unwrap() < hardness);
    assert!(home.contains("Coverage gaps: 1 (significant, no control or PFMEA)"));

    run_ok(
        &mut app,
        "add-action q-0017 Fix --type=process --responsible=me --due=2026-12-15",
    );
    let home = run_ok(&mut app, "page");
    assert!(attention(&home, "q-0017").is_none());
    assert!(home.contains("Open actions: 1 (earliest due 2026-12-15)"));
    let after = app.page_fmea(false, Some("q-0017")).unwrap();
    assert!(after.findings.is_empty());
    assert!(after
        .detail
        .unwrap()
        .fields
        .iter()
        .any(|(label, _)| label == "Action q-0019"));

    assert!(run_rejected(&mut app, "page documents").contains("page documents is not built yet"));
    assert!(run_rejected(&mut app, "page home --select=q-0017").contains("no selection"));
    assert!(run_ok(&mut app, "navigation").contains("    * pfmea            PFMEA\n"));
    assert!(!cli::is_mutating("page") && !cli::is_mutating("navigation"));
}

#[test]
fn control_plan_and_eight_d_pages_cross_link_the_pfmea() {
    let mut app = fmea_app();
    run_ok(
        &mut app,
        "rate-failure-cause q-0017 --detection-control=q-0015",
    );
    let plan = app.page_control_plan(Some("q-0012")).unwrap();
    assert_eq!(plan.kpis[0].value, "4");
    assert_eq!(plan.kpis[1].value, "1");
    assert_eq!(plan.kpis[3].value, "1");
    assert_eq!(
        plan.findings[0].items,
        vec!["q-0013 Part hardness [critical] @ Cooling line".to_owned()]
    );
    let detail = plan.detail.unwrap();
    assert!(detail.fields.contains(&(
        "Control q-0015 detects".to_owned(),
        crate::view_model::Cell::text("q-0017 Cooling pump failure")
    )));
    assert!(detail.fields.contains(&(
        "PFMEA failure modes".to_owned(),
        crate::view_model::Cell::text("q-0016 Temperature too high")
    )));
    let text = run_ok(&mut app, "page processctrl");
    assert!(text.contains("[no control]"));
    assert!(
        !text.lines().any(|line| line.ends_with(' ')),
        "no trailing spaces"
    );
    assert!(run_rejected(&mut app, "page processctrl --select=q-0016")
        .contains("is not an active assignment"));

    run_ok(
        &mut app,
        r#"open-8d q-0016 "Soft parts" --owner=QE --team=T"#,
    );
    run_ok(&mut app, r#"add-8d-analysis q-0018 machine "Pump wear""#);
    run_ok(
        &mut app,
        r#"add-8d-analysis q-0018 why "Why soft? Too hot""#,
    );
    let eight_d = app.page_eight_d(None).unwrap();
    assert_eq!(eight_d.kpis[1].value, "1");
    assert_eq!(
        eight_d.tables[0].rows[0].cells[6],
        crate::view_model::Cell::text("0/9")
    );
    let fields = eight_d.detail.unwrap().fields;
    let why = fields
        .iter()
        .position(|(label, _)| label == "Why 1")
        .unwrap();
    let machine = fields
        .iter()
        .position(|(label, _)| label == "6M machine")
        .unwrap();
    assert!(why < machine, "5-Why before 6M");
    assert!(eight_d.findings[0]
        .items
        .contains(&"no PFMEA failure cause named as root cause (D4)".to_owned()));
    assert!(run_rejected(&mut app, "page eightd --select=q-0017").contains("is not an 8D report"));
    assert!(run_ok(&mut app, "navigation").contains("    * eightd           8D Problem Solving\n"));
}

#[test]
fn system_characteristics_page_shows_use_control_analysis_and_dependencies() {
    // fmea_app: control q-0015 and failure mode q-0016 on q-0012 (water temperature).
    let mut app = fmea_app();
    run_ok(&mut app, "add-dependency q-0012 q-0013 influences");
    run_ok(
        &mut app,
        "define-characteristic \"Leak tightness\" --kind=product --value-space=boolean --significance=safety",
    );

    let page = run_ok(&mut app, "page systemchars --select=q-0008");
    assert!(page.contains("Characteristics: 5 (defined) | Significant: 3 (legal, safety, special or critical) | In use: 4 (on at least one subject) | Dependencies: 1 (between assignments) | Not analysed: 1 (significant, no PFMEA)"));
    let row = |id: &str| {
        page.lines()
            .find(|line| line.trim_start().starts_with(id))
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert_eq!(
        row("q-0008"),
        "q-0008 Water temperature process thermal [special] quantitative C 1 1/1 1 1"
    );
    assert_eq!(
        row("q-0009"),
        "q-0009 Part hardness product [critical] quantitative HRC 1 0/1 0 1"
    );
    assert_eq!(
        row("q-0019"),
        "q-0019 Leak tightness product [safety] boolean 0 0 0"
    );
    assert!(page.contains("    Assignment q-0012: Quench step (controlled, requirement 20-30 C, last value none); controls: q-0015 thermocouple; failure modes: q-0016 Temperature too high\n"));
    assert!(page.contains("--influences/hypothesized--> Part hardness @ Cooling line\n"));
    assert!(page.contains(
        "FINDING: 1 legal, safety, special or critical characteristics not used on any subject:\n    q-0019 Leak tightness [safety]\n"
    ));
    // The same line show-fmea writes.
    let not_analysed = "FINDING: 1 legal, safety, special or critical characteristics not analysed:\n    q-0013 Part hardness [critical] @ Cooling line\n";
    assert!(page.contains(not_analysed));
    assert!(run_ok(&mut app, "show-fmea").contains(not_analysed));

    assert!(run_rejected(&mut app, "page systemchars --select=q-0012")
        .contains("is not a characteristic"));
    assert!(
        run_ok(&mut app, "navigation").contains("    * systemchars      System Characteristics\n")
    );
}

#[test]
fn failure_mode_effect_and_cause_pages_catalogue_the_fmea_elements() {
    // fmea_app: control q-0015, failure mode q-0016 (S7), cause q-0017 (O6 D8, RPN 336).
    let mut app = fmea_app();
    for line in [
        r#"add-action q-0017 "Add flow sensor" --type=process --responsible="Maintenance lead" --due=2026-12-15"#,
        "rate-failure-cause q-0017 --occurrence=3 --detection=4 --detection-control=q-0015",
        r#"add-failure-mode q-0013 "Hardness too low" --effect="Soft parts" --effect-level=end --severity=8"#,
        r#"add-failure-cause q-0019 "Wrong alloy" --type=material --occurrence=2 --detection=6"#,
        r#"add-failure-mode q-0011 "Cycle too long" --effect="Lost output" --effect-level=local --severity=4"#,
        r#"open-8d q-0016 "Soft parts at customer" --owner=QE --team=T"#,
    ] {
        run_ok(&mut app, line);
    }
    let words = |page: &str, start: &str| {
        page.lines()
            .find(|line| line.trim_start().starts_with(start))
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };

    let modes = run_ok(&mut app, "page failuremodes");
    assert!(modes.contains("Failure modes: 3 (all) | High risk: 0 (worst RPN 100 and above) | Linked to actions: 1 (at least one action) | Real cases: 1 (with an 8D report) | Without cause: 1 (not analysed further)"));
    assert_eq!(
        words(&modes, "q-0016"),
        "q-0016 Temperature too high Water temperature @ Quench step Soft parts 7 1 84 [Medium] [L] 1 1 [open]"
    );
    assert_eq!(
        words(&modes, "q-0021"),
        "q-0021 Cycle too long Cycle time @ Cooling process Lost output 4 0 0 0 [no cause]"
    );
    assert!(modes.contains("    Cause q-0017: Cooling pump failure [process]: S7 O3 D4, RPN 84 (Medium), AP L, first RPN 336, open; actions: q-0018 (open)\n"));
    assert!(modes.contains("    8D q-0022: Soft parts at customer (open)\n"));
    assert!(modes.contains(
        "FINDING: 1 failure modes without a cause:\n    q-0021 Cycle too long on Cycle time @ Cooling process\n"
    ));

    let effects = run_ok(&mut app, "page effects --select=q-0019");
    assert!(effects.contains("Effects: 2 (text and level) | High severity: 1 (S 7 and above) | End effects: 1 (reach the end user) | Improved: 1 (RPN lower than first rated) | Worsened: 0 (RPN higher than first rated)"));
    assert_eq!(
        words(&effects, "Soft parts"),
        "Soft parts end 7, 8 q-0016, q-0019 2 [M] [improved]"
    );
    assert_eq!(
        words(&effects, "Lost output"),
        "Lost output local 4 q-0021 0"
    );
    assert!(effects.contains("  Selected effect: Soft parts\n"));
    assert!(effects.contains(
        "FINDING: 1 effects rated with different severities:\n    Soft parts (end): q-0016 S7, q-0019 S8\n"
    ));

    let causes = run_ok(&mut app, "page causes --select=q-0017");
    assert!(causes.contains("Causes: 2 (all) | High occurrence: 0 (O 7 and above) | Without prevention: 1 (no prevention control) | Without detection control: 1 (no Control Plan control) | Open: 2 (not closed)"));
    assert_eq!(words(&causes, "material"), "material 1 1 0 2");
    assert_eq!(words(&causes, "design"), "design 0 0 0");
    assert!(causes.contains("    Rating: S7 O3 D4, RPN 84 (Medium), AP L, first RPN 336\n"));
    assert!(causes.contains("    Action q-0018: Add flow sensor (open, due 2026-12-15)\n"));
    assert!(causes.contains(
        "FINDING: 1 causes without a prevention control:\n    q-0020 Wrong alloy (O2)\n"
    ));

    assert!(
        run_rejected(&mut app, "page causes --select=q-0016").contains("is not a failure cause")
    );
    assert!(
        run_rejected(&mut app, "page effects --select=q-0017").contains("is not a failure mode")
    );
    let navigation = run_ok(&mut app, "navigation");
    for line in [
        "    * failuremodes     Failure Modes\n",
        "    * effects          Effects\n",
        "    * causes           Causes\n",
    ] {
        assert!(navigation.contains(line), "{line}");
    }
}

#[test]
fn prevention_and_detection_control_pages_show_what_each_control_does_to_the_rating() {
    // fmea_app: control q-0015, failure mode q-0016, cause q-0017 (O6 D8, prevention "Pump
    // maintenance plan").
    let mut app = fmea_app();
    for line in [
        r#"register-asset --identity-label="Thermocouple TC-3" --serial-number=TC3"#,
        "set-control-gauge q-0015 asset-0001",
        "rate-failure-cause q-0017 --occurrence=3 --detection=4 --detection-control=q-0015",
        r#"add-failure-cause q-0016 "Pump clogged" --type=material --occurrence=7 --detection=8 --prevention="Pump maintenance plan""#,
        "add-control q-0013 --method=first_piece --technique=hardness --sample=1 --frequency=shift --reaction=x",
    ] {
        run_ok(&mut app, line);
    }
    let words = |page: &str, start: &str| {
        page.lines()
            .find(|line| line.trim_start().starts_with(start))
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };

    let prevention = run_ok(&mut app, "page prevention --select=q-0018");
    assert!(prevention.contains("Prevention controls: 1 (distinct) | Causes covered: 2 (with a prevention control) | Causes without: 0 (no prevention control) | Occurrence lowered: 1 (since first rated) | Occurrence 7+: 1 (still high)"));
    assert_eq!(
        words(&prevention, "Pump maintenance plan  "),
        "Pump maintenance plan q-0017, q-0018 material, process q-0016 7 [improved] [H] [open]"
    );
    assert!(prevention.contains(
        "    Cause q-0017: Cooling pump failure [process] -> q-0016 Temperature too high: O3, first O6, AP L, open\n"
    ));
    assert!(prevention.contains(
        "FINDING: 1 prevention controls whose causes still have occurrence 7 or more:\n    Pump maintenance plan: q-0018 O7\n"
    ));

    let detection = run_ok(&mut app, "page detection");
    assert!(detection.contains("Detection controls: 1 (detect a cause) | Not used: 1 (Control Plan controls detecting no cause) | Causes without: 1 (no detection control) | Detection improved: 1 (since first rated) | Gauge not in service: 1 (detection controls)"));
    assert_eq!(
        words(&detection, "q-0015"),
        "q-0015 thermocouple spc_chart Water temperature @ Quench step [asset-0001 registered] q-0017 4 [improved] [L]"
    );
    assert_eq!(
        words(&detection, "q-0019"),
        "q-0019 hardness first_piece Part hardness @ Cooling line"
    );
    assert!(detection.contains(
        "    Detects q-0017: Cooling pump failure (q-0016 Temperature too high): D4, first D8, AP L\n"
    ));
    assert!(detection.contains(
        "FINDING: 1 detection controls use a gauge that is not in service:\n    q-0015 uses asset-0001 Thermocouple TC-3 (registered)\n"
    ));
    assert!(run_ok(&mut app, "page detection --select=q-0019")
        .contains("    Detects: no PFMEA cause\n"));

    assert!(run_rejected(&mut app, "page prevention --select=q-0016")
        .contains("is not a failure cause with a prevention control"));
    assert!(run_rejected(&mut app, "page detection --select=q-0017")
        .contains("is not a Control Plan control"));
    let navigation = run_ok(&mut app, "navigation");
    assert!(navigation.contains("    * prevention       Prevention Controls\n"));
    assert!(navigation.contains("    * detection        Detection Controls\n"));
}

#[test]
fn process_flow_page_lists_the_structure_in_order_with_its_coverage() {
    // fmea_app: Cooling line q-0004 > Cooling process q-0005 > Quench step q-0006; control
    // q-0015 and failure mode q-0016 (cause q-0017, AP H) on water temperature q-0012.
    let mut app = fmea_app();
    run_ok(&mut app, r#"add-subject "Wash step" Step --parent=q-0005"#);
    run_ok(&mut app, "add-dependency q-0012 q-0013 influences");

    let page = run_ok(&mut app, "page processflow");
    assert!(page.contains("Subjects: 4 (in the flow) | With characteristics: 3 (at least one active assignment) | Controlled: 1 (of 4 assignments) | Gaps: 1 (significant, no control or PFMEA) | Empty: 1 (lowest subjects without characteristics)"));
    let rows = page
        .lines()
        .filter(|line| line.trim_start().starts_with(|c: char| c.is_ascii_digit()))
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>();
    assert_eq!(
        rows,
        vec![
            "1 q-0004 Cooling line System Part hardness 0/1 0 [1 gap(s)]",
            "2 q-0005 Cooling process Process Cycle time 0/1 0 [covered]",
            "3 q-0006 Quench step Step Water temperature 1 1/2 1 [H] [covered]",
            "4 q-0018 Wash step Step",
        ]
    );
    // Children are indented under their parent.
    assert!(page.contains("q-0005    Cooling process"));
    assert!(page.contains("q-0006      Quench step"));
    assert!(page.contains(
        "FINDING: 1 significant characteristics in the flow without a control or a PFMEA:\n    q-0004 Cooling line: q-0013 Part hardness [critical] (no control, no PFMEA)\n"
    ));
    assert!(page.contains(
        "FINDING: 1 lowest-level subjects without characteristics:\n    q-0018 Wash step\n"
    ));

    let quench = run_ok(&mut app, "page processflow --select=q-0006");
    assert!(quench.contains("    Path: Cooling line > Cooling process > Quench step\n"));
    assert!(quench.contains("    Assignment q-0012: Water temperature [process, special] requirement 20-30 C; controls: q-0015 thermocouple; failure modes: q-0016 Temperature too high\n"));
    assert!(quench.contains("    Dependency q-0019: Water temperature @ Quench step --influences--> Part hardness @ Cooling line\n"));

    assert!(run_rejected(&mut app, "page processflow --select=q-0012").contains("is not a subject"));
    assert!(run_ok(&mut app, "navigation").contains("    * processflow      Process Flow\n"));
}

#[test]
fn five_why_and_ishikawa_pages_read_the_8d_analysis() {
    // fmea_app: failure mode q-0016, cause q-0017 (S7 O6 D8, AP H).
    let mut app = fmea_app();
    for line in [
        "open-8d q-0016 \"Soft parts at customer\" --owner=QE --team=T",
        "add-8d-analysis q-0018 why \"Why soft? Quench too hot\"",
        "add-8d-analysis q-0018 machine \"Pump wear\"",
        "add-8d-analysis q-0018 why \"Why too hot? Pump failed\"",
        "add-8d-analysis q-0018 method \"No flow check\"",
        "add-8d-analysis q-0018 machine \"Worn impeller\"",
        "set-8d-root-cause q-0018 q-0017",
        r#"add-failure-mode q-0013 "Hardness too low" --effect="Soft parts" --effect-level=end --severity=8"#,
        "open-8d q-0024 \"Low hardness lot\" --owner=QE --team=T",
    ] {
        run_ok(&mut app, line);
    }
    let words = |page: &str, start: &str| {
        page.lines()
            .find(|line| line.trim_start().starts_with(start))
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };

    let why = run_ok(&mut app, "page why");
    assert!(why.contains("8D reports: 2 (all) | With 5 Why: 1 (at least one why) | Root cause named: 1 (a PFMEA cause) | Root cause AP H: 1 (still high priority)"));
    assert_eq!(
        words(&why, "q-0018"),
        "q-0018 Soft parts at customer [in_progress] q-0016 2 Why too hot? Pump failed q-0017 Cooling pump failure [H]"
    );
    assert!(why.contains("    Why 1: Why soft? Quench too hot\n    Why 2: Why too hot? Pump failed\n    Root cause: q-0017 Cooling pump failure [process]: S7 O6 D8, RPN 336 (Very High), AP H\n    Actions on it: none\n"));
    assert!(
        why.contains("FINDING: 1 open 8D reports without a 5 Why:\n    q-0025 Low hardness lot\n")
    );
    assert!(run_ok(&mut app, "page why --select=q-0025")
        .contains("    Why: not asked yet\n    Root cause: not named yet\n"));

    let ishikawa = run_ok(&mut app, "page ishikawa");
    assert!(ishikawa.contains("8D reports: 2 (all) | With 6M: 1 (at least one entry) | Entries: 3 (all categories) | Most named: Machine (2 entries)"));
    assert_eq!(
        words(&ishikawa, "q-0018"),
        "q-0018 Soft parts at customer [in_progress] . 2 1 . . . 2/6"
    );
    assert!(ishikawa.contains(
        "    Man: none\n    Machine: Pump wear; Worn impeller\n    Method: No flow check\n"
    ));
    assert!(ishikawa.contains("    Root cause: q-0017 Cooling pump failure\n"));
    assert!(ishikawa
        .contains("FINDING: 1 open 8D reports without a 6M entry:\n    q-0025 Low hardness lot\n"));

    assert!(run_rejected(&mut app, "page ishikawa --select=q-0016").contains("is not an 8D report"));
    let navigation = run_ok(&mut app, "navigation");
    assert!(navigation.contains("    * ishikawa         Ishikawa / 6M\n"));
    assert!(navigation.contains("    * why              5 Why\n"));
}

#[test]
fn risk_trajectory_and_change_impact_pages_follow_history_and_dependencies() {
    // fmea_app: control q-0015, failure mode q-0016 (S7) on q-0012, cause q-0017 (O6 D8).
    // Assignments: q-0011 cycle time, q-0012 water temperature [special], q-0013 hardness
    // [critical], q-0014 operator competence.
    let mut app = fmea_app();
    for line in [
        "rate-failure-cause q-0017 --occurrence=7",
        "rate-failure-cause q-0017 --occurrence=3 --detection=4 --detection-control=q-0015",
        "rate-failure-cause q-0017 --status=in_progress",
        r#"add-failure-cause q-0016 "Wrong setpoint" --type=human --occurrence=4 --detection=5"#,
        "add-dependency q-0014 q-0012 influences",
        "add-dependency q-0012 q-0013 influences --evidence=known",
        "add-dependency q-0011 q-0013 influences",
    ] {
        run_ok(&mut app, line);
    }
    let words = |page: &str, start: &str| {
        page.lines()
            .find(|line| line.trim_start().starts_with(start))
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };

    let trajectory = run_ok(&mut app, "page risktrajectory");
    assert!(trajectory.contains("Lines: 2 (rated) | Improved: 1 (RPN lower than first) | Worsened: 0 (RPN higher than first) | Unchanged: 1 (as first rated) | Total RPN: 476 > 224 (-252 since first rated)"));
    // A status change alone is not a step.
    assert_eq!(
        words(&trajectory, "q-0017"),
        "q-0017 Cooling pump failure q-0016 336 > 392 > 84 336 84 -252 [H > L] 2 [improved]"
    );
    assert_eq!(
        words(&trajectory, "q-0018"),
        "q-0018 Wrong setpoint q-0016 140 140 140 0 [M] 0 unchanged"
    );
    assert_eq!(words(&trajectory, "[H]"), "[H] 1 0");
    assert_eq!(words(&trajectory, "[L]"), "[L] 0 1");
    assert!(trajectory.contains("(add-failure-cause): S7 O6 D8, RPN 336 (Very High), AP H\n"));
    assert!(trajectory.contains("(rate-failure-cause): S7 O7 D8, RPN 392 (Very High), AP H\n"));
    assert!(trajectory.contains("(rate-failure-cause): S7 O3 D4, RPN 84 (Medium), AP L\n"));
    assert!(!trajectory.contains("FINDING"));

    // A worse rating than the first is a finding.
    run_ok(&mut app, "rate-failure-cause q-0018 --occurrence=6");
    assert!(run_ok(&mut app, "page risktrajectory").contains(
        "FINDING: 1 lines whose RPN rose since first rated:\n    q-0018 Wrong setpoint: RPN 140 -> 210\n"
    ));

    let impact = run_ok(&mut app, "page changeimpact --select=q-0014");
    assert!(impact.contains("Assignments: 4 (active) | Dependencies: 3 (between assignments) | Drive others: 3 (a change reaches another) | Reach significant: 3 (legal, safety, special or critical) | Hypothesized: 2 (not yet confirmed)"));
    assert_eq!(
        words(&impact, "q-0013  "),
        "q-0013 Part hardness @ Cooling line [critical] 0 3 0"
    );
    // q-0018 is now S7 O6 D5, AP H, on water temperature, which q-0014 reaches.
    assert_eq!(
        words(&impact, "q-0014  "),
        "q-0014 Operator competence @ Quench step 2 0 2 [H]"
    );
    assert!(impact.contains("    q-0012 (depth 1): Water temperature @ Quench step [special] via q-0014 --influences/hypothesized--> q-0012\n    q-0013 (depth 2): Part hardness @ Cooling line [critical] via q-0012 --influences/known--> q-0013\n    Depends on: nothing\n"));
    assert!(impact.contains("FINDING: 2 hypothesized dependencies leading to a significant characteristic (confirm or reject them):\n    q-0019: Operator competence @ Quench step --influences--> Water temperature @ Quench step [special]\n    q-0021: Cycle time @ Cooling process --influences--> Part hardness @ Cooling line [critical]\n"));

    assert!(
        run_rejected(&mut app, "page risktrajectory --select=q-0016")
            .contains("is not a failure cause")
    );
    assert!(run_rejected(&mut app, "page changeimpact --select=q-0017")
        .contains("is not an active assignment"));
    let navigation = run_ok(&mut app, "navigation");
    assert!(navigation.contains("    * risktrajectory   Risk Trajectory & Propagation\n"));
    assert!(navigation.contains("    * changeimpact     Change Impact\n"));
}

#[test]
fn evidence_and_validation_prove_whether_an_action_worked() {
    // fmea_app: control q-0015, failure mode q-0016, cause q-0017 (S7 O6 D8, AP H).
    let mut app = fmea_app();
    run_ok(
        &mut app,
        r#"add-action q-0017 "Add flow sensor" --type=process --responsible=M --due=2026-12-15"#,
    );
    run_ok(
        &mut app,
        r#"add-action q-0017 "Second pump" --type=design --responsible=E --due=2027-01-15"#,
    );
    assert!(cli::is_mutating("add-evidence") && cli::is_mutating("validate-action"));

    // Rules: validation only for done actions, on the action's own evidence, an effective
    // verdict only on passing evidence, never before the evidence date.
    assert!(run_rejected(
        &mut app,
        "validate-action q-0018 q-0015 --result=effective --date=2026-12-20"
    )
    .contains("q-0018 is open; validate it when it is completed or closed"));
    assert_eq!(
        run_ok(
            &mut app,
            r#"add-evidence q-0018 "Flow test 1" --kind=test --result=fail --date=2026-12-10"#
        )
        .trim(),
        "created quality.evidence q-0020: Flow test 1 for action q-0018 (test, fail, 2026-12-10)"
    );
    run_ok(&mut app, "set-action-status q-0018 completed");
    assert!(run_rejected(
        &mut app,
        "validate-action q-0018 q-0020 --result=effective --date=2026-12-11"
    )
    .contains("an effective validation needs passing evidence"));
    assert!(run_rejected(
        &mut app,
        "validate-action q-0018 q-0020 --result=not_effective --date=2026-12-09"
    )
    .contains("validation date 2026-12-09 is before the evidence date 2026-12-10"));
    run_ok(
        &mut app,
        r#"validate-action q-0018 q-0020 --result=not_effective --date=2026-12-11 --note="sensor misplaced""#,
    );
    run_ok(
        &mut app,
        r#"add-evidence q-0018 "Flow test 2" --kind=trial_run --result=pass --date=2026-12-18 --reference=TR-12"#,
    );
    run_ok(
        &mut app,
        "validate-action q-0018 q-0022 --result=effective --date=2026-12-20",
    );
    run_ok(
        &mut app,
        r#"add-evidence q-0015 "Cpk study" --kind=capability_study --result=pass --date=2026-11-01 --reference="Cpk 1.67""#,
    );
    run_ok(
        &mut app,
        r#"add-evidence q-0015 "Drift check" --kind=measurement --result=fail --date=2026-12-01"#,
    );
    assert!(run_rejected(
        &mut app,
        "add-evidence q-0016 X --kind=test --result=pass --date=2026-12-01"
    )
    .contains("q-0016 is neither a PFMEA action nor a Control Plan control"));
    assert!(run_rejected(
        &mut app,
        "add-evidence q-0018 X --kind=test --result=pass --date=2026-13-01"
    )
    .contains("--date must be a date YYYY-MM-DD"));
    assert!(run_rejected(
        &mut app,
        "validate-action q-0018 q-0024 --result=effective --date=2026-12-20"
    )
    .contains("q-0024 is not evidence for q-0018"));
    run_ok(&mut app, "set-action-status q-0019 completed");

    let words = |page: &str, start: &str| {
        page.lines()
            .find(|line| line.trim_start().starts_with(start))
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let evidence = run_ok(&mut app, "page evidence");
    assert!(evidence.contains("Evidence: 4 (all) | Pass: 2 (passed) | Fail: 2 (failed) | Inconclusive: 0 (not decided) | Done without evidence: 1 (completed or closed actions)"));
    assert_eq!(
        words(&evidence, "q-0022"),
        "q-0022 Flow test 2 trial run q-0018 Add flow sensor [pass] 2026-12-18 TR-12"
    );
    assert!(evidence.contains("FINDING: 1 completed or closed actions without evidence:\n    q-0019 Second pump on q-0017\n"));
    assert!(evidence.contains("FINDING: 1 controls whose latest evidence failed:\n    q-0015 thermocouple on Water temperature @ Quench step: q-0025 Drift check (2026-12-01)\n"));

    let validation = run_ok(&mut app, "page validation --select=q-0018");
    assert!(validation.contains("Actions: 2 (done or validated) | Effective: 1 (latest validation) | Not effective: 0 (latest validation) | Awaiting: 1 (done, not validated) | Effective, line AP H: 1 (line not re-rated)"));
    assert_eq!(
        words(&validation, "q-0018  "),
        "q-0018 Add flow sensor q-0017 [completed] 1 pass / 1 fail 2026-12-11 not effective > 2026-12-20 effective [effective] 336 [H]"
    );
    assert!(validation.contains(
        "    Validation q-0021: 2026-12-11 not effective on evidence q-0020: sensor misplaced\n"
    ));
    assert!(validation.contains("FINDING: 1 actions validated effective while their line is still AP H (re-rate the line):\n    q-0018 Add flow sensor on q-0017\n"));

    // Re-rating the line clears that finding and shows the RPN fall; a second action found
    // not effective, with nothing open on the cause, needs a follow-up.
    run_ok(
        &mut app,
        "rate-failure-cause q-0017 --occurrence=3 --detection=4 --detection-control=q-0015",
    );
    run_ok(
        &mut app,
        r#"add-evidence q-0019 "Pump trial" --kind=trial_run --result=fail --date=2027-01-20"#,
    );
    run_ok(
        &mut app,
        "validate-action q-0019 q-0026 --result=not_effective --date=2027-01-21",
    );
    let validation = run_ok(&mut app, "page validation");
    assert!(!validation.contains("still AP H"));
    assert!(words(&validation, "q-0018  ").ends_with("[effective] 336 > 84 [L]"));
    assert!(validation.contains("FINDING: 1 actions not effective with no open follow-up action on the same cause:\n    q-0019 Second pump on q-0017\n"));

    // The action's workspace offers both forms and shows the evidence in its thread.
    let workspace = app.object_workspace("q-0018", None, None).unwrap();
    let verbs = workspace
        .actions
        .iter()
        .map(|form| form.verb.as_str())
        .collect::<Vec<_>>();
    assert!(verbs.contains(&"add-evidence") && verbs.contains(&"validate-action"));
    let navigation = run_ok(&mut app, "navigation");
    assert!(navigation.contains("    * evidence         Evidence & Tests\n"));
    assert!(navigation.contains("    * validation       Validation Trajectory\n"));
}

#[test]
fn pages_show_a_past_state_without_anything_recorded_later() {
    // fmea_app: cause q-0017 S7 O6 D8 (RPN 336, AP H).
    let mut app = fmea_app();
    let before = app.history_last_position();
    run_ok(
        &mut app,
        "rate-failure-cause q-0017 --occurrence=3 --detection=4 --detection-control=q-0015",
    );

    let past = run_ok(&mut app, &format!("page risktrajectory --as-of={before}"));
    assert!(past.starts_with(&format!(
        "State as of {before} (history position {before})
Risk Trajectory
"
    )));
    assert!(past.contains("Total RPN: 336 > 336 (0 since first rated)"));
    assert!(!past.contains("RPN 84"), "{past}");
    let past_home = run_ok(&mut app, &format!("page --as-of={before}"));
    assert!(past_home.contains("High risk lines: 1 (FMEA lines at AP H)"));

    // The view is only for the one call.
    let now = run_ok(&mut app, "page risktrajectory");
    assert!(now.contains("Total RPN: 336 > 84 (-252 since first rated)"));
    assert!(run_ok(&mut app, "page").contains("High risk lines: 0 (none at AP H)"));

    assert!(
        run_rejected(&mut app, "page pfmea --as-of=9999").contains("beyond the recorded history")
    );
}

#[test]
fn risk_matrix_and_actions_pages_follow_the_open_fmea_pages() {
    // fmea_app: cause q-0017 is S7 O6 D8 (RPN 336, AP H).
    let mut app = fmea_app();
    run_ok(
        &mut app,
        "add-failure-cause q-0016 Sensor --type=process --occurrence=2 --detection=2",
    );
    let matrix = app.page_risk_matrix(Some("7-6")).unwrap();
    let severity_7 = &matrix.tables[0].rows[3];
    assert_eq!(severity_7.id, "S7");
    assert_eq!(
        severity_7.cells[6],
        crate::view_model::Cell::Pill("1".to_owned(), crate::view_model::Tone::Red)
    );
    assert_eq!(
        severity_7.cells[2],
        crate::view_model::Cell::Pill("1".to_owned(), crate::view_model::Tone::Green)
    );
    assert_eq!(matrix.tables[1].rows[0].id, "q-0017", "highest RPN first");
    assert_eq!(matrix.tables[2].title, "Selected cell S7 O6");
    assert_eq!(matrix.tables[2].rows.len(), 1);
    assert_eq!(matrix.kpis[1].value, "1");
    assert!(run_rejected(&mut app, "page riskmatrix --select=0-3").contains("is not a matrix cell"));

    run_ok(
        &mut app,
        "add-action q-0017 Fix --type=process --responsible=me --due=2026-12-15",
    );
    run_ok(&mut app, "set-action-status q-0019 completed");
    let actions = app.page_actions(None).unwrap();
    assert_eq!(actions.kpis[3].value, "1");
    assert_eq!(
        actions.findings[0].items,
        vec!["q-0019 Fix on q-0017".to_owned()],
        "done, but the line was not re-rated"
    );
    run_ok(&mut app, "rate-failure-cause q-0017 --occurrence=2");
    let rerated = run_ok(&mut app, "page actions --select=q-0019");
    assert!(!rerated.contains("FINDING"));
    assert!(rerated.contains("PFMEA line: q-0017 Cooling pump failure (S7 O2 D8, RPN 112, AP M)"));
    assert!(run_rejected(&mut app, "page actions --select=q-0017").contains("is not an action"));
}

#[test]
fn object_workspace_follows_the_digital_thread_and_isolates_layers() {
    let mut app = fmea_app();
    run_ok(
        &mut app,
        r#"add-action q-0017 "Add flow sensor" --type=process --responsible=me --due=2026-12-15"#,
    );
    run_ok(
        &mut app,
        r#"open-8d q-0016 "Soft parts" --owner=QE --team=T"#,
    );
    run_ok(
        &mut app,
        "rate-failure-cause q-0017 --occurrence=3 --detection=4 --detection-control=q-0015",
    );

    // Object and context: the centre, the thread down to it, its direct links.
    let workspace = app.object_workspace("q-0012", None, None).unwrap();
    assert_eq!(workspace.title, "Water temperature @ Quench step");
    assert_eq!(workspace.active_layer, "characteristics");
    assert_eq!(
        workspace
            .thread
            .iter()
            .map(|step| step.id.as_str())
            .collect::<Vec<_>>(),
        vec!["q-0004", "q-0005", "q-0006", "q-0012"]
    );
    let links = workspace
        .context
        .rows
        .iter()
        .map(|row| row.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(links, vec!["q-0006", "q-0008", "q-0015", "q-0016"]);

    // Layers: counts of what is connected below the centre; empty PRS-000 layers listed.
    let count = |id: &str| {
        workspace
            .layers
            .iter()
            .find(|layer| layer.id == id)
            .map(|layer| (layer.count, layer.available))
            .unwrap()
    };
    assert_eq!(count("fmea"), (2, true));
    assert_eq!(count("quality"), (2, true));
    assert_eq!(count("controls"), (1, true));
    assert_eq!(count("functions"), (0, false));

    // Isolate and inspect: the cause sits under its failure mode, not under its control.
    let text = run_ok(&mut app, "workspace q-0012 --layer=fmea --select=q-0017");
    assert!(text.contains(
        "Thread: q-0004 Cooling line > q-0005 Cooling process > q-0006 Quench step > q-0012 Water temperature @ Quench step\n"
    ));
    assert!(text.contains("*FMEA (2)*"));
    assert!(text.contains("No content in the demo yet: Functions, Measurements"));
    let cause_row = text
        .lines()
        .find(|line| line.trim_start().starts_with("q-0017  failure cause"))
        .unwrap();
    for part in ["S7 O3 D4, RPN 84, AP L", "[open]", "failure_mode q-0016"] {
        assert!(cause_row.contains(part), "{cause_row}");
    }
    assert!(text.contains("  Inspect q-0017 Cooling pump failure\n"));
    assert!(text.contains("    detection_control: q-0015\n"));
    assert!(text.contains("Centre on q-0017 (workspace q-0017)"));

    // A different centre isolates a different part of the same thread.
    let quality = run_ok(&mut app, "workspace q-0016 --layer=quality");
    assert!(quality.contains("q-0018  action"));
    assert!(quality.contains("q-0019  eight d"));
    let cause = run_ok(&mut app, "workspace q-0017");
    assert!(!cause.contains("q-0019"), "the 8D is not below the cause");

    // History: the multi-layer timeline, and the state at an earlier point.
    let history = run_ok(&mut app, "workspace q-0012 --layer=history");
    assert!(history.contains("Timeline"));
    assert!(history
        .lines()
        .any(|line| line.contains("fmea") && line.contains("rate-failure-cause")));
    let before = run_ok(&mut app, "workspace q-0012 --as-of=15");
    assert!(before.contains("State as of 15"));
    assert!(before.contains("| FMEA (0) |"), "{before}");
    assert!(before.contains("Controls (1)"), "{before}");

    // Start page and errors.
    let start = run_ok(&mut app, "workspace");
    assert!(start.contains("q-0004  subject         Cooling line"));
    assert!(run_rejected(&mut app, "workspace q-0012 --select=q-0001")
        .contains("q-0001 is not in the characteristics layer of q-0012"));
    assert!(run_rejected(&mut app, "workspace q-0012 --layer=functions")
        .contains("the functions layer has no content in the demo yet"));
    assert!(run_rejected(&mut app, "workspace q-0012 --layer=nope").contains("nope is not a layer"));
    assert!(run_rejected(&mut app, "workspace q-9999").contains("not an object"));
    assert_eq!(
        run_line(&mut app, "workspace q-0012 q-0013").exit_code,
        cli::USAGE_EXIT_CODE
    );
    assert_eq!(
        run_line(&mut app, "workspace q-0012 --layer=").exit_code,
        cli::USAGE_EXIT_CODE
    );
    assert!(!cli::is_mutating("workspace"));
}

#[test]
fn forms_object_cards_and_search_follow_the_workspace() {
    use crate::view_model::FieldKind;
    let mut app = fmea_app();

    // Forms: lists come from the model, filled forms become ordinary journaled commands.
    let workspace = app.object_workspace("q-0016", None, None).unwrap();
    let cause = workspace
        .actions
        .iter()
        .find(|form| form.verb == "add-failure-cause")
        .unwrap();
    let fields = cause.fields();
    assert_eq!(fields[0].label, "Cause");
    assert!(matches!(&fields[1].kind, FieldKind::Choice(c) if c.len() == 5));
    match &fields[5].kind {
        FieldKind::Choice(controls) => assert_eq!(controls[0].0, "q-0015"),
        other => panic!("{other:?}"),
    }
    let values = ["Valve stuck", "process", "4", "5", "", "q-0015"]
        .map(str::to_owned)
        .to_vec();
    let line = cause.command_line(&values).unwrap();
    assert_eq!(
        line,
        "add-failure-cause q-0016 \"Valve stuck\" --type=process --occurrence=4 --detection=5 --detection-control=q-0015"
    );
    assert!(run_ok(&mut app, &line).contains("created quality.failure_cause q-0018"));
    let mut missing = values.clone();
    missing[2].clear();
    assert!(cause
        .command_line(&missing)
        .unwrap_err()
        .contains("Occurrence is required"));
    let mut wrong = values.clone();
    wrong[1] = "magic".to_owned();
    assert!(cause.command_line(&wrong).is_err());
    assert_eq!(
        cause.template(),
        "add-failure-cause q-0016 <cause> --type=process --occurrence=<occurrence> --detection=<detection>"
    );

    // Object card: properties, relations both ways, forms, newest history first.
    let card = app.object_card_at("q-0016", None).unwrap();
    assert_eq!(card.title, "Temperature too high");
    assert!(card
        .properties
        .iter()
        .any(|(name, value)| name == "severity" && value == &crate::view_model::Cell::text("7")));
    assert!(card
        .relations
        .iter()
        .any(|line| line.direction == "up" && line.id == "q-0012"));
    assert!(card
        .relations
        .iter()
        .any(|line| line.direction == "down" && line.id == "q-0018"));
    assert_eq!(card.history[0].object_id, "q-0016");
    assert!(card.actions.iter().any(|form| form.verb == "open-8d"));
    let workspace = app.object_workspace("q-0012", None, None).unwrap();
    assert!(workspace
        .timeline
        .iter()
        .any(|event| event.object_id == "q-0018" && event.layer == "fmea"));

    // Search: identity or exact name, through the Query Engine.
    let found = app.workspace_search("Valve stuck", None).unwrap();
    assert_eq!(found.tables[0].rows[0].id, "q-0018");
    let found = app.workspace_search("q-0012", None).unwrap();
    assert_eq!(found.tables[0].rows.len(), 1);
    assert!(app.workspace_search("Valve", None).unwrap().tables[0]
        .rows
        .is_empty());
    assert!(app.workspace_search("  ", None).is_err());
    let start = app.workspace_start_forms(None).unwrap();
    assert_eq!(start[1].verb, "add-subject");
}

#[test]
fn equipment_has_a_workspace_with_calibrations_forms_and_history() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"register-asset --identity-label="Gauge G-7" --serial-number=G7"#,
    );
    run_ok(
        &mut app,
        r#"record-calibration --asset-id=asset-0001 --performed-at=2026-11-01T08:00:00Z --accepted-at=2026-11-01T09:00:00Z --next-calibration-due=2027-11-01T09:00:00Z --note="in tolerance""#,
    );

    let start = app.workspace_start().unwrap();
    assert!(start.tables[0]
        .rows
        .iter()
        .any(|row| row.id == "asset-0001"));
    let workspace = app.object_workspace("asset-0001", None, None).unwrap();
    assert_eq!(workspace.title, "Gauge G-7");
    assert_eq!(workspace.object_type, "equipment");
    assert_eq!(workspace.active_layer, "maintenance");
    let calibrations = &workspace.layer.tables[1];
    assert_eq!(calibrations.title, "Calibrations");
    assert_eq!(calibrations.rows.len(), 2);
    assert!(workspace
        .actions
        .iter()
        .any(|form| form.verb == "record-calibration"));
    assert_eq!(workspace.timeline.len(), 2);

    // A past state reads the asset as it was; Events stay current-only, and says so.
    let text = run_ok(&mut app, "workspace asset-0001 --as-of=1");
    assert!(
        text.contains("calibration due 2026-08-15T10:00:00Z"),
        "{text}"
    );
    assert!(text.contains("shown for the current state only"));

    // The card and search work for equipment too.
    let card = app.object_card_at("asset-0001", None).unwrap();
    assert!(card
        .properties
        .iter()
        .any(|(name, value)| name == "serial number"
            && value == &crate::view_model::Cell::text("G7")));
    let found = app.workspace_search("Gauge G-7", None).unwrap();
    assert_eq!(found.tables[0].rows[0].id, "asset-0001");
    let register = app
        .workspace_start_forms(None)
        .unwrap()
        .into_iter()
        .find(|form| form.verb == "register-asset")
        .unwrap();
    assert!(register
        .template()
        .contains("--registered-at=<registered-at>"));
}

#[test]
fn a_control_names_its_gauge_and_the_thread_reaches_the_calibration() {
    let mut app = quality_app();
    run_ok(
        &mut app,
        r#"register-asset --identity-label="Thermocouple TC-3" --serial-number=TC3"#,
    );
    run_ok(
        &mut app,
        r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#,
    );
    run_ok(
        &mut app,
        r#"add-control q-0012 --method=spc_chart --technique=thermocouple --sample=1 --frequency=continuous --reaction="stop quench" --gauge=asset-0001"#,
    );
    assert!(run_rejected(
        &mut app,
        "add-control q-0013 --method=audit --technique=a --sample=1 --frequency=w --reaction=x --gauge=asset-0002"
    )
    .contains("asset-0002 is machine, not measuring equipment"));
    assert!(run_rejected(
        &mut app,
        "add-control q-0013 --method=audit --technique=a --sample=1 --frequency=w --reaction=x --gauge=q-0001"
    )
    .contains("q-0001 is not registered equipment"));

    // Not yet calibrated: the Control Plan names the gauge and finds it not in service.
    let plan = run_ok(&mut app, "show-control-plan");
    assert!(plan.contains("gauge: asset-0001 Thermocouple TC-3 (registered,"));
    assert!(plan.contains("FINDING: 1 control(s) use a gauge that is not in service:"));
    // The Control Plan page says the same as the text plan.
    let page = run_ok(&mut app, "page processctrl --select=q-0012");
    assert!(page.contains("[asset-0001 registered]"));
    assert!(page.contains("Control q-0015 gauge: asset-0001 Thermocouple TC-3 (registered,"));
    assert!(page.contains(
        "FINDING: 1 control(s) use a gauge that is not in service:\n    q-0015 uses asset-0001 Thermocouple TC-3 (registered)"
    ));
    run_ok(
        &mut app,
        "record-calibration --asset-id=asset-0001 --performed-at=2026-11-01T08:00:00Z --accepted-at=2026-11-01T09:00:00Z --next-calibration-due=2027-11-01T09:00:00Z",
    );
    let plan = run_ok(&mut app, "show-control-plan");
    assert!(plan.contains(
        "gauge: asset-0001 Thermocouple TC-3 (in_service, calibration due 2027-11-01T09:00:00Z)"
    ));
    assert!(!plan.contains("not in service"));
    let page = run_ok(&mut app, "page processctrl");
    assert!(page.contains("[asset-0001 in service]"));
    assert!(!page.contains("not in service"));

    // set-control-gauge on an existing control, through the form.
    run_ok(
        &mut app,
        "add-control q-0013 --method=first_piece --technique=hardness --sample=1 --frequency=shift --reaction=x",
    );
    let workspace = app.object_workspace("q-0016", None, None).unwrap();
    let form = workspace
        .actions
        .iter()
        .find(|form| form.verb == "set-control-gauge")
        .unwrap();
    match &form.fields()[0].kind {
        crate::view_model::FieldKind::Choice(choices) => {
            assert_eq!(
                choices.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(),
                vec!["asset-0001"],
                "only measuring equipment is offered"
            );
        }
        other => panic!("{other:?}"),
    }
    let line = form.command_line(&["asset-0001".to_owned()]).unwrap();
    assert_eq!(
        run_ok(&mut app, &line).trim(),
        "q-0016: gauge none -> asset-0001"
    );
    assert!(cli::is_mutating("set-control-gauge"));

    // The thread: the gauge sees the controls that use it; a control sees its gauge.
    let gauge = app.object_workspace("asset-0001", None, None).unwrap();
    let down = gauge
        .context
        .rows
        .iter()
        .map(|row| row.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(down, vec!["q-0015", "q-0016"]);
    let control = app.object_workspace("q-0015", None, None).unwrap();
    assert!(control
        .context
        .rows
        .iter()
        .any(|row| row.id == "asset-0001"));
}

#[test]
fn the_easy_way_records_a_risk_prevention_and_detection_in_one_step_each() {
    let mut app = DemoApp::new();
    let empty = run_ok(&mut app, "show-worksheet");
    assert!(empty.contains("Start with \"New item\""));
    assert!(empty.contains("New item (next step): easy-item"));

    // One step from nothing: level, part, characteristic and assignment.
    let item = run_ok(
        &mut app,
        r#"easy-item "Moulding press" "Porosity" --requirement="no voids" --significance=critical --value-space=boolean"#,
    );
    assert!(item.contains("created quality.structure_level q-0001: Part"));
    assert!(item.contains("created quality.assignment q-0004: Porosity @ Moulding press"));
    let sheet = app.worksheet(None).unwrap();
    assert_eq!(sheet.selected.as_deref(), Some("q-0004"));
    let next = |sheet: &crate::view_model::Worksheet| {
        sheet
            .buttons
            .iter()
            .find(|button| button.suggested)
            .map(|button| button.label)
    };
    assert_eq!(next(&sheet), Some("New risk"));

    // A failure mode and its first cause together; selecting the item finds that line.
    let risk = run_ok(
        &mut app,
        r#"easy-risk q-0004 "Voids in part" "Mould too cold" --effect="Part leaks" --severity=8 --occurrence=6 --detection=8"#,
    );
    assert!(risk.contains("S8 O6 D8"));
    let sheet = app.worksheet(Some("q-0004")).unwrap();
    assert_eq!(sheet.selected.as_deref(), Some("q-0006"));
    assert_eq!(next(&sheet), Some("Prevention"));

    // Prevention can be written on a cause that exists, with the new occurrence.
    run_ok(
        &mut app,
        r#"set-prevention q-0006 "Mould temperature controller" --occurrence=3"#,
    );
    let sheet = app.worksheet(Some("q-0006")).unwrap();
    assert_eq!(next(&sheet), Some("Detection"));
    let detection = run_ok(
        &mut app,
        r#"easy-detection q-0006 --technique="X-ray" --method=check_sheet --sample=5 --frequency="each shift" --reaction="quarantine lot" --detection=4"#,
    );
    assert!(detection.contains("created quality.control q-0007"));
    assert!(detection.contains("S8 O3 D4"));
    let text = run_ok(&mut app, "show-worksheet --select=q-0006");
    assert!(text.contains("Prevention: Mould temperature controller"));
    assert!(text.contains("Detection: X-ray (check sheet, sample 5, each shift)"));
    assert!(text.contains("severity 8, occurrence 3, detection 4"));
    // The line is dealt with; what is left is the paper for the people doing the work.
    assert!(text.contains("issue instruction"));

    // The ordinary views see the same records.
    let fmea = run_ok(&mut app, "show-fmea");
    assert!(fmea.contains("detection: q-0007 check_sheet (X-ray, sample 5, each shift)"));
    assert!(fmea.contains("prevention: Mould temperature controller"));
    assert!(run_ok(&mut app, "show-control-plan").contains("q-0007 check_sheet: X-ray"));
}

#[test]
fn the_easy_commands_write_nothing_when_they_refuse() {
    let mut app = fmea_app();
    let last = app.history_last_position();
    for (line, why) in [
        (
            r#"easy-item "New part" "Part hardness" --significance=safety"#,
            "already defined with significance critical",
        ),
        (
            r#"easy-item "New part" "Flash" --value-space=nothing"#,
            "not allowed",
        ),
        (
            r#"easy-risk q-0011 "Too slow" "Worn pump" --effect="Late" --severity=5 --occurrence=11 --detection=4"#,
            "occurrence",
        ),
        (
            r#"easy-risk q-0011 "Too slow" "Worn pump" --effect="Late" --severity=5 --occurrence=3 --detection=4 --type=weather"#,
            "not allowed",
        ),
        (
            r#"easy-detection q-0017 --technique=probe --method=check_sheet --sample=1 --frequency=daily --reaction=stop --detection=0"#,
            "detection",
        ),
        // The assignment already has an SPC chart: that check is linked, not recorded twice.
        (
            r#"easy-detection q-0017 --technique=probe --method=spc_chart --sample=1 --frequency=daily --reaction=stop"#,
            "already controlled",
        ),
        (
            r#"set-prevention q-0017 "Pump maintenance plan""#,
            "nothing changes",
        ),
        (r#"set-prevention q-0017 "  ""#, "must not be empty"),
    ] {
        let output = cli::run_command(&mut app, &cli::split_command_line(line).unwrap());
        assert_ne!(output.exit_code, 0, "{line}");
        assert!(output.stderr.contains(why), "{line}: {}", output.stderr);
    }
    assert_eq!(
        app.history_last_position(),
        last,
        "a refusal wrote something"
    );

    // The existing check is offered for the cause and links it.
    let sheet = app.worksheet(Some("q-0017")).unwrap();
    assert!(sheet.hint.starts_with("This item already has a check"));
    assert_eq!(
        sheet
            .buttons
            .iter()
            .filter(|button| button.suggested)
            .map(|button| button.label)
            .collect::<Vec<_>>(),
        vec!["Detection", "Existing check"]
    );
    let existing = sheet
        .buttons
        .iter()
        .find(|button| button.label == "Existing check")
        .and_then(|button| button.form.clone())
        .expect("a control exists on the assignment");
    let line = existing
        .command_line(&["q-0015".to_owned(), "3".to_owned()])
        .unwrap();
    assert_eq!(
        line,
        "rate-failure-cause q-0017 --detection-control=q-0015 --detection=3"
    );
    run_ok(&mut app, &line);
    // Detection is there now; the only step that can remain is an action.
    let sheet = app.worksheet(Some("q-0017")).unwrap();
    assert!(sheet
        .buttons
        .iter()
        .all(|button| !button.suggested || button.label == "New action"));
}

#[test]
fn wording_can_be_corrected_and_the_old_wording_stays_in_the_history() {
    // fmea_app: part q-0006, failure mode q-0016, cause q-0017, no detection control linked.
    let mut app = fmea_app();
    let last = app.history_last_position();
    for (line, why) in [
        (
            r#"correct-text q-0017 --cause="Cooling pump failure""#,
            "nothing changes",
        ),
        // One field that cannot be written stops the whole correction.
        (
            r#"correct-text q-0017 --cause="Pump worn" --technique=probe"#,
            "has no technique to correct",
        ),
        (
            r#"correct-text q-0017 --cause="Pump worn" --part="Cooling process""#,
            "already used by q-0005",
        ),
        (
            r#"correct-text q-0016 --mode=Hot"#,
            "is not a line of the list",
        ),
        (r#"correct-text q-0017 --severity=1"#, "unknown option"),
        (r#"correct-text q-0017 --cause="  ""#, "must not be empty"),
    ] {
        let output = cli::run_command(&mut app, &cli::split_command_line(line).unwrap());
        assert_ne!(output.exit_code, 0, "{line}");
        assert!(output.stderr.contains(why), "{line}: {}", output.stderr);
    }
    assert_eq!(
        app.history_last_position(),
        last,
        "a refusal wrote something"
    );

    let report = run_ok(
        &mut app,
        r#"correct-text q-0017 --part="Quench station" --mode="Water too hot" --cause="Cooling pump worn" --effect="Soft parts""#,
    );
    assert!(report.contains("q-0006: name Quench step -> Quench station"));
    assert!(report.contains("q-0016: mode Temperature too high -> Water too hot"));
    assert!(report.contains("q-0017: cause Cooling pump failure -> Cooling pump worn"));
    // The effect was given as it already reads, so it is not written again.
    assert!(!report.contains("effect"));
    let fmea = run_ok(&mut app, "show-fmea");
    assert!(fmea.contains("Water too hot") && fmea.contains("Cooling pump worn"));
    assert!(fmea.contains("Quench station (q-0006)"));
    // The old wording is still there to be read.
    let history = run_ok(&mut app, "export-history");
    assert!(history.contains("Cooling pump failure"));
    assert!(history.contains("correct-text"));

    // The form offers every text the line has, as it reads now.
    let sheet = app.worksheet(Some("q-0017")).unwrap();
    let form = sheet
        .buttons
        .iter()
        .find(|button| button.label == "Correct text")
        .and_then(|button| button.form.clone())
        .expect("a line is selected");
    assert_eq!(
        form.fields()
            .iter()
            .map(|field| field.default.as_str())
            .collect::<Vec<_>>(),
        vec![
            "Quench station",
            "Water too hot",
            "Soft parts",
            "Cooling pump worn",
            "Pump maintenance plan"
        ]
    );
}

#[test]
fn a_correction_of_wording_does_not_count_as_updating_the_pfmea_for_an_8d() {
    let mut app = fmea_app();
    run_ok(
        &mut app,
        "rate-failure-cause q-0017 --detection-control=q-0015",
    );
    run_ok(
        &mut app,
        r#"open-8d q-0016 "Soft parts at customer" --owner=QE --team=QE"#,
    );
    run_ok(&mut app, "set-8d-root-cause q-0018 q-0017");
    let not_updated = "PFMEA line q-0017 was not updated after the 8D was opened (D7)";
    run_ok(
        &mut app,
        r#"correct-text q-0017 --cause="Cooling pump worn""#,
    );
    assert!(run_ok(&mut app, "show-8d q-0018").contains(not_updated));
    // A new prevention is an update.
    run_ok(&mut app, r#"set-prevention q-0017 "Flow monitoring""#);
    assert!(!run_ok(&mut app, "show-8d q-0018").contains(not_updated));
}

/// The button the easy view highlights as the next step.
fn next_button(app: &mut DemoApp, select: &str) -> Option<&'static str> {
    app.worksheet(Some(select))
        .unwrap()
        .buttons
        .iter()
        .find(|button| button.suggested)
        .map(|button| button.label)
}

#[test]
fn the_work_instruction_follows_the_records_and_training_is_per_revision() {
    // Fixture ids: part q-0002, assignment q-0004, cause q-0006, control q-0007.
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"easy-item "Moulding press" "Porosity" --requirement="no voids" --significance=critical --value-space=boolean"#,
    );
    assert!(run_ok(&mut app, "show-instruction").contains("nothing to instruct yet"));
    assert!(run_rejected(&mut app, "issue-instruction q-0002").contains("record a check"));
    run_ok(
        &mut app,
        r#"easy-risk q-0004 "Voids in part" "Mould too cold" --effect="Part leaks" --severity=8 --occurrence=3 --detection=8"#,
    );
    run_ok(
        &mut app,
        r#"set-prevention q-0006 "Mould temperature controller""#,
    );
    // Paper is not suggested while the analysis of the part lacks something.
    assert_eq!(next_button(&mut app, "q-0006"), Some("Detection"));
    run_ok(
        &mut app,
        r#"easy-detection q-0006 --technique="X-ray" --method=check_sheet --sample=5 --frequency="each shift" --reaction="quarantine lot" --detection=4"#,
    );
    assert_eq!(next_button(&mut app, "q-0006"), Some("Instruction"));

    // The text is written from the records; nobody types it.
    let draft = run_ok(&mut app, "show-instruction q-0002");
    assert!(draft.contains("Moulding press: not issued"));
    assert!(draft.contains(
        "1. Porosity [critical]\n   Must be: no voids\n   Watch for: Voids in part\n   Prevent:\n     - Mould temperature controller\n   Check:\n     - X-ray (check sheet), sample 5, each shift\n       If not OK: quarantine lot"
    ));

    let issued = run_ok(&mut app, "issue-instruction q-0002");
    assert!(issued.contains("created quality.work_instruction q-0008"));
    assert!(issued.contains("revision 1"));
    assert!(run_rejected(&mut app, "issue-instruction q-0002").contains("already current"));
    assert_eq!(next_button(&mut app, "q-0006"), Some("Training"));

    let last = app.history_last_position();
    for (line, why) in [
        ("record-training q-0008 Ana", "--date is required"),
        (
            "record-training q-0008 Ana --date=monday",
            "must be a date YYYY-MM-DD",
        ),
        (
            r#"record-training q-0008 " " --date=2026-12-07"#,
            "must not be empty",
        ),
        (
            "record-training q-0002 Ana --date=2026-12-07",
            "is not a quality.work_instruction",
        ),
    ] {
        assert!(run_rejected(&mut app, line).contains(why), "{line}");
    }
    assert_eq!(
        app.history_last_position(),
        last,
        "a refusal wrote something"
    );
    run_ok(
        &mut app,
        "record-training q-0008 Ana --date=2026-12-07 --trainer=Boris",
    );
    assert!(
        run_rejected(&mut app, "record-training q-0008 Ana --date=2026-12-08")
            .contains("already recorded")
    );
    assert_eq!(next_button(&mut app, "q-0006"), None);

    // A change of what is done makes the instruction out of date without anyone marking it.
    run_ok(
        &mut app,
        r#"set-prevention q-0006 "Mould heating interlock""#,
    );
    assert_eq!(next_button(&mut app, "q-0006"), Some("Instruction"));
    let stale = run_ok(&mut app, "show-instruction q-0002");
    assert!(stale.contains("revision 1, out of date"));
    // The revision in force still reads as it was issued.
    assert!(stale.contains("- Mould temperature controller"));
    assert!(stale.contains("What it would say now:"));
    assert!(stale.contains("- Mould heating interlock"));

    let again = run_ok(&mut app, "issue-instruction q-0002");
    assert!(again.contains("revision 2"));
    assert!(again.contains("train again: Ana"));
    assert!(
        run_rejected(&mut app, "record-training q-0008 Cene --date=2026-12-09")
            .contains("is the one in force")
    );
    assert_eq!(next_button(&mut app, "q-0006"), Some("Training"));
    let training = run_ok(&mut app, "page training");
    assert!(training.contains("train again"));
    assert!(training.contains("Ana: Moulding press"));
    // Before it is issued again, the page marks what the next revision would change.
    run_ok(&mut app, r#"set-prevention q-0006 "Mould heater alarm""#);
    let changed = run_ok(&mut app, "page instructions --select=q-0002");
    assert!(
        changed.contains("[-      - Mould heating interlock]"),
        "{changed}"
    );
    assert!(
        changed.contains("[+      - Mould heater alarm]"),
        "{changed}"
    );
    run_ok(
        &mut app,
        r#"set-prevention q-0006 "Mould heating interlock""#,
    );
    let instructions = run_ok(&mut app, "page instructions --select=q-0002");
    assert!(instructions.contains("revision 2, current"));
    assert!(instructions.contains("Moulding press: revision 2, in force"));

    let form = app
        .worksheet(Some("q-0006"))
        .unwrap()
        .buttons
        .into_iter()
        .find(|button| button.label == "Training")
        .and_then(|button| button.form)
        .expect("an instruction is in force");
    let line = form
        .command_line(&["Ana".to_owned(), "2026-12-09".to_owned(), String::new()])
        .unwrap();
    run_ok(&mut app, &line);
    assert_eq!(next_button(&mut app, "q-0006"), None);
}

#[test]
fn a_design_cause_is_a_dfmea_line_and_a_risk_can_say_where_it_comes_from() {
    // fmea_app: process cause q-0017 on water temperature (q-0012); hardness is q-0013.
    let mut app = fmea_app();
    let last = app.history_last_position();
    let risk = |from: &str| {
        format!(
            r#"easy-risk q-0013 "Too soft" "Wrong steel grade" --effect="Wears early" --severity=7 --occurrence=2 --detection=5 --type=design --from={from}"#
        )
    };
    for (from, why) in [("q-0013", "cannot depend on itself"), ("q-0006", "is not")] {
        assert!(run_rejected(&mut app, &risk(from)).contains(why), "{from}");
    }
    assert_eq!(
        app.history_last_position(),
        last,
        "a refusal wrote something"
    );

    let done = run_ok(&mut app, &risk("q-0012"));
    assert!(done.contains("q-0012 --influences/hypothesized/unspecified--> q-0013"));

    let dfmea = app.page_fmea(true, None).unwrap();
    let pfmea = app.page_fmea(false, None).unwrap();
    assert_eq!(dfmea.tables[0].rows.len(), 1);
    assert_eq!(pfmea.tables[0].rows.len(), 1);
    assert_eq!(pfmea.tables[0].rows[0].id, "q-0017");
    let design = dfmea.tables[0].rows[0].id.clone();
    assert!(app
        .page_fmea(false, Some(&design))
        .unwrap_err()
        .contains("is not a PFMEA line"));
    assert!(dfmea
        .detail
        .unwrap()
        .fields
        .iter()
        .any(|(label, _)| label == "Influenced by"));

    // The diagram link is seen from the line, and is not made twice.
    let sheet = run_ok(&mut app, &format!("show-worksheet --select={design}"));
    assert!(sheet.contains("Influenced by: Water temperature @ Quench step"));
    assert!(sheet.contains("Analysed in: DFMEA"));
    let second = run_ok(
        &mut app,
        r#"easy-risk q-0013 "Case too thin" "Quench too short" --effect="Wears early" --severity=6 --occurrence=2 --detection=5 --from=q-0012"#,
    );
    assert!(!second.contains("quality.dependency"));
}

#[test]
fn an_fmea_can_be_looked_at_as_a_tree_a_ranking_and_a_list_of_actions() {
    let mut app = fmea_app();
    run_ok(
        &mut app,
        r#"add-action q-0017 "Second pump" --type=process --responsible=E --due=2027-01-15"#,
    );

    let table = app.page("pfmea", None).unwrap();
    let column = |name: &str| {
        let index = table.tables[0].columns.iter().position(|c| c == name);
        table.tables[0].rows[0].cells[index.unwrap()].clone()
    };
    assert_eq!(
        column("Effect"),
        crate::view_model::Cell::text("Soft parts")
    );
    assert_eq!(
        column("Cause"),
        crate::view_model::Cell::text("Cooling pump failure")
    );

    let tree = app.page("pfmea-structure", None).unwrap();
    assert_eq!(tree.id, "pfmea-structure");
    let text = run_ok(&mut app, "page pfmea-structure");
    for expected in [
        "Quench step",
        "Failure: Temperature too high -> Soft parts",
        "Cause: Cooling pump failure",
        "Detection: none",
        "Action: Second pump",
    ] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }
    // Every row of the tree leads to the line it belongs to.
    for row in &tree.tables[0].rows {
        let shown = app.page("pfmea-structure", Some(&row.id)).unwrap();
        assert_eq!(shown.detail.unwrap().title, "Selected line q-0017");
    }
    // Searching the tree keeps what a match hangs on and what hangs on it.
    let found = tree.tables[0].filtered("pump failure");
    assert_eq!(found.rows.len(), tree.tables[0].rows.len());
    assert!(found.title.contains("shown for \"pump failure\""));
    assert!(tree.tables[0].filtered("no such word").rows.is_empty());
    assert_eq!(tree.tables[0].filtered("  "), tree.tables[0]);

    let ranking = app.page("pfmea-ranking", None).unwrap();
    assert_eq!(ranking.tables[0].rows[0].id, "q-0017");
    let actions = app.page("pfmea-actions", None).unwrap();
    assert_eq!(actions.tables[0].rows.len(), 1);
    assert_eq!(actions.tables[0].rows[0].id, "q-0017");
    assert!(actions
        .actions
        .iter()
        .all(|action| action.command != "page pfmea-actions"));
    // A design analysis without a line still shows all of its views.
    for view in ["dfmea", "dfmea-structure", "dfmea-ranking", "dfmea-actions"] {
        assert!(
            app.page(view, None).unwrap().tables[0].rows.is_empty(),
            "{view}"
        );
    }
}

#[test]
fn pages_ask_with_the_same_forms_and_icons_as_the_easy_view() {
    use crate::view_model::{FieldArg, FieldKind};
    let mut app = fmea_app();

    let cause = app.easy_form(Some("q-0017"), "Add cause", false).unwrap();
    assert_eq!(cause.verb, "add-failure-cause");
    // The part, the failure mode or the item stand for the line.
    for record in ["q-0016", "q-0012"] {
        assert!(
            app.easy_form(Some(record), "New risk", false).is_ok(),
            "{record}"
        );
    }
    assert!(app
        .easy_form(Some("q-0001"), "New action", false)
        .unwrap_err()
        .contains("pick another row"));

    // From the DFMEA a new cause starts as a design cause.
    let preset = |design: bool, app: &mut DemoApp| {
        let form = app.easy_form(Some("q-0017"), "New risk", design).unwrap();
        form.fields()
            .into_iter()
            .find(|field| field.arg == FieldArg::Option("type"))
            .unwrap()
            .default
            .clone()
    };
    assert_eq!(preset(true, &mut app), "design");
    assert_eq!(preset(false, &mut app), "process");

    // An action exists, so that its status can be asked for too.
    run_ok(
        &mut app,
        r#"add-action q-0017 "Add flow sensor" --type=process --responsible=me --due=2026-12-15"#,
    );
    // Every icon offered exists, and the closed lists offer exactly what the model accepts.
    let mut offered = std::collections::BTreeMap::new();
    for button in [
        "New item",
        "New risk",
        "Detection",
        "Control",
        "New action",
        "Action status",
    ] {
        let form = app.easy_form(Some("q-0017"), button, false).unwrap();
        for field in form.fields() {
            if let FieldKind::Pick { options, free } = &field.kind {
                for option in options {
                    let drawn = crate::icons::svg(option.icon, 28, crate::icons::INK);
                    assert!(drawn.is_some(), "no icon {}", option.icon);
                }
                let mut values = options.iter().map(|o| o.value).collect::<Vec<_>>();
                // A text to start from is free; no value is offered twice.
                let count = values.len();
                values.sort_unstable();
                values.dedup();
                assert_eq!(values.len(), count, "{}", field.label);
                offered.insert(field.label.clone(), (*free, values));
            }
        }
    }
    let closed = |label: &str| {
        let (free, values) = &offered[label];
        assert!(!free, "{label}");
        values.clone()
    };
    let sorted = |values: &[&'static str]| {
        let mut values = values.to_vec();
        values.sort_unstable();
        values
    };
    use crate::quality_model::{CONTROL_METHODS, SIGNIFICANCES, VALUE_SPACES};
    assert_eq!(closed("Kind of check"), sorted(&CONTROL_METHODS));
    assert_eq!(
        closed("Where the cause lies"),
        sorted(&crate::fmea_model::CAUSE_TYPES)
    );
    assert_eq!(
        closed("Type of action"),
        sorted(&crate::fmea_model::ACTION_TYPES)
    );
    assert_eq!(
        closed("New status"),
        sorted(&crate::fmea_model::ACTION_STATUSES)
    );
    assert_eq!(closed("Measured as"), sorted(&VALUE_SPACES));
    // "none" is no pick: leaving the special class empty is how it is none.
    let class = closed("Special class");
    assert!(class.iter().all(|value| SIGNIFICANCES.contains(value)));
    assert!(!class.contains(&"none"));
    // The lists to start a text from are long enough to be worth an icon each.
    assert!(offered["What can go wrong"].1.len() >= 24);
    assert!(offered["How it is detected"].1.len() >= 20);
    assert!(offered["What must be right"].1.len() >= 20);

    // A picked text goes into the command as typed; a closed list refuses anything else.
    let detection = app.easy_form(Some("q-0017"), "Detection", false).unwrap();
    let mut values = [
        "Go / no-go gauge",
        "check_sheet",
        "1",
        "hourly",
        "stop",
        "4",
        "",
    ]
    .map(str::to_owned)
    .to_vec();
    assert!(detection
        .command_line(&values)
        .unwrap()
        .contains("--technique=\"Go / no-go gauge\""));
    values[1] = "guesswork".to_owned();
    assert!(detection
        .command_line(&values)
        .unwrap_err()
        .contains("must be one of the offered values"));
}

#[test]
fn a_falling_running_ppk_is_a_finding_and_a_kpi_before_the_limit_is_broken() {
    let mut app = quality_app();
    // A steady process says nothing about the trend.
    for i in 0..30 {
        let value = 25.0 + if i % 2 == 0 { 0.4 } else { -0.4 };
        run_ok(
            &mut app,
            &format!("record-value q-0012 {value:.2} --basis=measured --reference=gauge"),
        );
    }
    let steady = app.page("spc", Some("q-0012")).unwrap();
    assert!(!steady
        .findings
        .iter()
        .any(|finding| finding.title.contains("Ppk is falling")));
    assert!(app
        .page("kpi", Some("ppk-falling"))
        .unwrap()
        .detail
        .is_some());
    // The mean then drifts toward the limit of 30: still inside it, and the Ppk is falling.
    for i in 0..30 {
        let value = 25.0 + 0.1 * i as f64 + if i % 2 == 0 { 0.4 } else { -0.4 };
        run_ok(
            &mut app,
            &format!("record-value q-0012 {value:.2} --basis=measured --reference=gauge"),
        );
    }
    let drifting = app.page("spc", Some("q-0012")).unwrap();
    let finding = drifting
        .findings
        .iter()
        .find(|finding| finding.title.contains("Ppk is falling"))
        .expect("a finding about the falling Ppk");
    assert!(finding.items[0].starts_with("the Ppk of 10 values at a time went from"));
    // The KPI counts it (one is a watch, not yet off target).
    let kpis = app.page("kpi", None).unwrap();
    let row = kpis.tables[0]
        .rows
        .iter()
        .find(|row| row.id == "ppk-falling")
        .unwrap();
    assert!(row.cells.iter().any(|cell| matches!(
        cell,
        crate::view_model::Cell::Text(text) if text.contains("1 characteristics whose Ppk is falling")
    )));
}

#[test]
fn spc_charts_and_capability_come_from_the_recorded_values() {
    let mut app = quality_app();
    // Nothing recorded: the page says so and offers nothing to select.
    let empty = app.page("spc", None).unwrap();
    assert!(empty.tables[0].rows.is_empty());
    assert!(empty.findings[0].title.contains("record numeric values"));
    assert!(app.page("spc", Some("q-0012")).is_err());

    let record = |app: &mut DemoApp, value: &str| {
        run_ok(
            app,
            &format!("record-value q-0012 {value} --basis=measured --reference=gauge"),
        )
    };
    for value in ["24", "25", "23", "26", "24", "25", "27", "24", "25", "26"] {
        record(&mut app, value);
    }
    // The values of the other kinds are not numbers to chart.
    let list = app.page("spc", None).unwrap();
    assert_eq!(list.tables[0].rows.len(), 1);
    assert_eq!(list.tables[0].rows[0].id, "q-0012");
    assert!(list.charts.is_empty());

    // The assignment, its characteristic or its element each select it.
    for select in ["q-0012", "q-0008", "q-0006"] {
        let page = app.page("spc", Some(select)).unwrap();
        assert_eq!(page.charts.len(), 2, "{select}");
    }
    let page = app.page("spc", Some("q-0012")).unwrap();
    // Mean 24.9, average moving range 16 / 9: sigma 1.576, limits 20 to 30.
    let kpi = |label: &str| {
        page.kpis
            .iter()
            .find(|kpi| kpi.label == label)
            .map(|kpi| (kpi.value.clone(), kpi.foot.clone()))
            .unwrap()
    };
    assert_eq!(kpi("Cpk"), ("1.036".to_owned(), "marginal".to_owned()));
    assert_eq!(kpi("Cp").0, "1.058");
    assert_eq!(kpi("Mean").0, "24.9");
    assert_eq!(kpi("Signals").0, "0");
    let main = &page.charts[0];
    assert_eq!(main.points.len(), 10);
    assert_eq!(
        main.lines
            .iter()
            .map(|line| line.label.as_str())
            .collect::<Vec<_>>(),
        ["UCL", "CL", "LCL"]
    );
    assert_eq!(page.charts[1].points.len(), 9);
    assert!(page.findings.is_empty());

    // Subgroups of three: three whole groups, the tenth value is left out.
    let grouped = app.page("spc-xbar3", Some("q-0012")).unwrap();
    assert_eq!(grouped.charts[0].points.len(), 3);
    assert_eq!(grouped.charts[1].points.len(), 3);
    assert!(grouped.title.contains("subgroups of 3"));
    // Too few values for subgroups of five twice over: the individuals chart is drawn.
    assert!(
        app.page("spc-xbar5", Some("q-0012")).unwrap().charts[0]
            .points
            .len()
            == 2
    );

    // The same page as text and as HTML.
    let text = run_ok(&mut app, "page spc --select=q-0012");
    assert!(text.contains("UCL ") && text.contains("o") && text.contains("Individual values"));
    let html = crate::view_model::render_start_html(&page, "/", &|id, _, _| format!("/x/{id}"));
    assert!(html.contains("<svg") && html.contains("<polyline") && !html.contains("<script"));

    // A value far away is a signal: the page names the point.
    record(&mut app, "40");
    let signalled = app.page("spc", Some("q-0012")).unwrap();
    assert_eq!(signalled.charts[0].flagged, vec![10]);
    assert!(signalled.findings[0].items[0].contains("point 11 (40): beyond a control limit"));
    assert_eq!(
        signalled
            .kpis
            .iter()
            .find(|kpi| kpi.label == "Signals")
            .unwrap()
            .value,
        "1"
    );
    // An earlier state shows the earlier chart: the position of the value before the last.
    let history = run_ok(&mut app, "history q-0012");
    let lines = history
        .lines()
        .filter(|line| {
            line.split_whitespace()
                .next()
                .is_some_and(|word| word.parse::<u64>().is_ok())
        })
        .collect::<Vec<_>>();
    let before = lines[lines.len() - 2].split_whitespace().next().unwrap();
    let earlier = app.page_at("spc", Some("q-0012"), Some(before)).unwrap();
    assert_eq!(earlier.charts[0].points.len(), 10);
    assert!(earlier.findings.is_empty());
}

#[test]
fn a_gage_rr_study_is_recorded_and_worked_out_when_shown() {
    let mut app = quality_app();
    let empty = app.page("msa", None).unwrap();
    assert!(empty.tables[0].rows.is_empty());
    assert!(empty.findings[0].title.contains("no study yet"));
    assert!(app.page("msa", Some("q-0001")).is_err());

    let study = r#"add-msa-study "Thermocouple study" --appraisers=2 --parts=3 --trials=2 --date=2026-12-01 --tolerance=60 --values="10 12 20 21 30 30 11 12 20 22 31 29""#;
    // A study needs all its values, a real date and a control that exists.
    for (line, expected) in [
        (
            study.replace("--appraisers=2", "--appraisers=1"),
            "appraisers must be",
        ),
        (study.replace("29\"", "\""), "need 12"),
        (study.replace("2026-12-01", "01.12.2026"), "YYYY-MM-DD"),
        (study.replace("--tolerance=60", "--tolerance=0"), "above 0"),
        (
            format!("{study} --control=q-0001"),
            "not a Control Plan control",
        ),
    ] {
        assert!(run_rejected(&mut app, &line).contains(expected), "{line}");
    }
    let usage = run_line(&mut app, "add-msa-study");
    assert_eq!(usage.exit_code, cli::USAGE_EXIT_CODE);
    let before = run_ok(&mut app, "show-characteristics");
    assert!(run_ok(&mut app, study).contains("created quality.msa-study"));
    assert_eq!(run_ok(&mut app, "show-characteristics"), before);

    let list = app.page("msa", None).unwrap();
    assert_eq!(list.tables[0].rows.len(), 1);
    let id = list.tables[0].rows[0].id.clone();
    assert!(list.charts.is_empty());

    let page = app.page("msa", Some(&id)).unwrap();
    let kpi = |label: &str| {
        page.kpis
            .iter()
            .find(|kpi| kpi.label == label)
            .map(|kpi| (kpi.value.clone(), kpi.foot.clone()))
            .unwrap()
    };
    // Worked out by hand in msa_model's tests: GRR 11.96% of the total variation.
    assert_eq!(kpi("GRR"), ("12%".to_owned(), "conditional".to_owned()));
    assert_eq!(kpi("Reproducibility").0, "0%");
    assert_eq!(kpi("Categories").0, "11");
    // 6 x 1.18 against a tolerance of 60.
    assert_eq!(kpi("Of tolerance").0, "11.8%");
    assert_eq!(page.charts.len(), 1);
    assert_eq!(page.charts[0].points.len(), 6);
    assert_eq!(page.tables[1].rows.len(), 5);
    assert!(page.findings[0].items[0].contains("acceptable only for some uses"));
    let text = run_ok(&mut app, &format!("page msa --select={id}"));
    assert!(text.contains("Gage R&R") && text.contains("Part to part"));

    // The form of "New study" asks for what the command needs, and no line is needed.
    let form = app.easy_form(None, "New study", false).unwrap();
    assert_eq!(form.verb, "add-msa-study");
    let labels = form
        .fields()
        .iter()
        .map(|field| field.label.clone())
        .collect::<Vec<_>>();
    assert!(labels.iter().any(|label| label.starts_with("Values:")));
    assert!(labels.iter().any(|label| label.starts_with("Appraisers")));

    // Wrong values do not leave a half-recorded study behind.
    assert!(app.page("msa", None).unwrap().tables[0].rows.len() == 1);
}

#[test]
fn operations_follow_orders_and_maintenance_on_the_machines_of_the_register() {
    use crate::view_model::FieldKind;
    let mut app = DemoApp::new();
    // Nothing yet: each page says what to do.
    assert!(app.page("operations", None).unwrap().findings[0]
        .title
        .contains("no machine"));
    assert!(app.page("production", None).unwrap().findings[0]
        .title
        .contains("no production order"));
    assert!(app.page("maintenance", None).unwrap().findings[0]
        .title
        .contains("no maintenance"));

    run_ok(
        &mut app,
        r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#,
    );
    run_ok(
        &mut app,
        r#"register-asset --identity-label="Lathe L-1" --asset-class=machine --serial-number=L1"#,
    );
    run_ok(
        &mut app,
        r#"register-asset --identity-label="Caliper C-1" --asset-class=measuring_equipment --serial-number=C1"#,
    );
    let order = r#"add-production-order "Housing run" --product=Housing --quantity=500 --due=2026-12-20 --machine=asset-0001"#;
    for (line, expected) in [
        (order.replace("--quantity=500", "--quantity=0"), "above 0"),
        (
            order.replace("--quantity=500", "--quantity=many"),
            "whole number",
        ),
        (order.replace("2026-12-20", "20.12.2026"), "YYYY-MM-DD"),
        (order.replace("asset-0001", "asset-0003"), "not a machine"),
        (
            order.replace("asset-0001", "asset-0099"),
            "not registered equipment",
        ),
        (
            order.replace("--product=Housing ", ""),
            "--product is required",
        ),
    ] {
        assert!(run_rejected(&mut app, &line).contains(expected), "{line}");
    }
    assert_eq!(
        run_line(&mut app, "add-production-order").exit_code,
        cli::USAGE_EXIT_CODE
    );
    run_ok(&mut app, order);
    run_ok(
        &mut app,
        r#"add-production-order "Shaft run" --product=Shaft --quantity=100 --due=2026-12-10 --machine=asset-0002"#,
    );

    // Orders are listed in the order they are due.
    let production = app.page("production", None).unwrap();
    let ids = production.tables[0]
        .rows
        .iter()
        .map(|row| row.id.clone())
        .collect::<Vec<_>>();
    assert_eq!(ids.len(), 2);
    assert!(production.tables[0].rows[0]
        .cells
        .iter()
        .any(|cell| matches!(cell, crate::view_model::Cell::Text(text) if text == "Shaft run")));
    let (housing, shaft) = (ids[1].clone(), ids[0].clone());

    // Reporting production starts and completes an order; a wrong number changes nothing.
    assert!(
        run_rejected(&mut app, &format!("report-production {housing} 501"))
            .contains("more than the 500")
    );
    assert!(
        run_rejected(&mut app, &format!("report-production {housing} lots"))
            .contains("whole number")
    );
    assert!(run_rejected(&mut app, &format!("report-production {housing} 0")).contains("already"));
    assert!(
        run_ok(&mut app, &format!("report-production {housing} 310"))
            .contains("310 of 500 done (in_progress)")
    );
    assert!(
        run_rejected(&mut app, &format!("set-order-status {housing} completed"))
            .contains("report the production first")
    );
    assert!(
        run_rejected(&mut app, &format!("set-order-status {shaft} completed"))
            .contains("it can become in_progress or cancelled")
    );
    assert!(
        run_rejected(&mut app, &format!("set-order-status {housing} finished"))
            .contains("not allowed")
    );
    assert!(run_ok(&mut app, &format!("report-production {housing} 500")).contains("(completed)"));
    assert!(
        run_rejected(&mut app, &format!("report-production {housing} 400"))
            .contains("is completed")
    );
    assert!(
        run_rejected(&mut app, &format!("set-order-status {housing} cancelled"))
            .contains("stays so")
    );
    run_ok(&mut app, &format!("set-order-status {shaft} in_progress"));

    // Maintenance stops a machine and the page says what that does to the work planned on it.
    let task = r#"add-maintenance "Spindle service" --machine=asset-0002 --kind=corrective --planned=2026-12-09"#;
    assert!(run_rejected(&mut app, &task.replace("corrective", "random")).contains("--kind"));
    assert!(
        run_rejected(&mut app, &task.replace("asset-0002", "asset-0003")).contains("not a machine")
    );
    assert!(
        run_rejected(&mut app, &task.replace(" --machine=asset-0002", ""))
            .contains("--machine is required")
    );
    run_ok(&mut app, task);
    let maintenance = app.page("maintenance", None).unwrap();
    let service = maintenance.tables[0].rows[0].id.clone();
    assert_eq!(
        maintenance
            .kpis
            .iter()
            .find(|k| k.label == "Corrective open")
            .unwrap()
            .value,
        "1"
    );
    assert!(app.page("operations", None).unwrap().findings.is_empty());
    run_ok(
        &mut app,
        &format!("set-maintenance-status {service} in_progress"),
    );

    let operations = app.page("operations", None).unwrap();
    let now = |page: &crate::view_model::Page, machine: &str| {
        let row = page.tables[0]
            .rows
            .iter()
            .find(|row| row.id == machine)
            .unwrap();
        match &row.cells[4] {
            crate::view_model::Cell::Pill(text, _) => text.clone(),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(now(&operations, "asset-0002"), "in maintenance");
    assert_eq!(now(&operations, "asset-0001"), "idle");
    assert_eq!(
        operations.tables[0].rows.len(),
        2,
        "measuring equipment is not a machine"
    );
    assert!(operations.findings[0].items[0]
        .contains("Shaft run is in progress on asset-0002 Lathe L-1, which is in maintenance"));
    assert_eq!(
        operations
            .kpis
            .iter()
            .find(|k| k.label == "In maintenance")
            .unwrap()
            .value,
        "1"
    );
    // The same finding on the other two pages.
    assert_eq!(
        app.page("production", None).unwrap().findings,
        operations.findings
    );
    assert_eq!(
        app.page("maintenance", None).unwrap().findings,
        operations.findings
    );
    run_ok(
        &mut app,
        &format!("set-maintenance-status {service} completed"),
    );
    assert!(run_rejected(
        &mut app,
        &format!("set-maintenance-status {service} in_progress")
    )
    .contains("stays so"));
    let after = app.page("operations", Some("asset-0002")).unwrap();
    assert_eq!(now(&after, "asset-0002"), "running ".to_owned() + &shaft);
    assert_eq!(
        after.tables.len(),
        3,
        "the machine's orders and its maintenance"
    );
    assert!(after.findings.is_empty());
    assert!(app.page("operations", Some("asset-0003")).is_err());
    assert!(app.page("production", Some("nothing")).is_err());

    // The forms of the buttons.
    let form = |app: &mut DemoApp, select: Option<&str>, button: &str| {
        app.easy_form(select, button, false)
    };
    let new_order = form(&mut app, Some("asset-0002"), "New order").unwrap();
    assert_eq!(new_order.verb, "add-production-order");
    let machine = new_order
        .fields()
        .into_iter()
        .find(|field| field.label == "Machine")
        .unwrap();
    assert_eq!(machine.default, "asset-0002");
    assert!(matches!(&machine.kind, FieldKind::Choice(choices) if choices.len() == 2));
    let status = form(&mut app, Some(&shaft), "Order status").unwrap();
    let FieldKind::Pick { options, free } = &status.fields()[0].kind else {
        panic!()
    };
    assert!(!free);
    assert_eq!(
        options.iter().map(|o| o.value).collect::<Vec<_>>(),
        ["completed", "cancelled"]
    );
    assert!(options
        .iter()
        .all(|o| crate::icons::svg(o.icon, 28, crate::icons::INK).is_some()));
    assert!(form(&mut app, Some(&housing), "Order status")
        .unwrap_err()
        .contains("stays so"));
    assert!(form(&mut app, Some("asset-0001"), "Report production")
        .unwrap_err()
        .contains("not a production order"));
    assert!(form(&mut app, None, "Report production")
        .unwrap_err()
        .contains("none is picked"));
    let report = form(&mut app, Some(&shaft), "Report production").unwrap();
    assert_eq!(report.fields()[0].default, "0");
    assert!(report.fields()[0].label.contains("of 100"));
    let maintenance_form = form(&mut app, None, "New maintenance").unwrap();
    let kind = maintenance_form
        .fields()
        .into_iter()
        .find(|field| field.label == "Kind")
        .unwrap();
    let FieldKind::Pick { options, .. } = &kind.kind else {
        panic!()
    };
    assert_eq!(
        options.iter().map(|o| o.value).collect::<Vec<_>>(),
        crate::operations_model::MAINTENANCE_KINDS
    );

    // An earlier state shows the earlier orders.
    let early = app.page_at("production", None, Some("1")).unwrap();
    assert!(early.tables[0].rows.is_empty());
}

#[test]
fn kpis_are_counted_from_records_and_judged_against_targets() {
    use crate::view_model::{Cell, Page};
    // Value, target and status of a KPI row.
    fn row(page: &Page, id: &str) -> (String, String, String) {
        let row = page.tables[0].rows.iter().find(|row| row.id == id).unwrap();
        let text = |cell: &Cell| match cell {
            Cell::Text(text) | Cell::Link(text) | Cell::Pill(text, _) => text.clone(),
        };
        (
            text(&row.cells[1]),
            text(&row.cells[2]),
            text(&row.cells[3]),
        )
    }
    let mut app = DemoApp::new();
    let empty = app.page("kpi", None).unwrap();
    assert_eq!(
        empty.tables[0].rows.len(),
        crate::kpi_model::CATALOGUE.len()
    );
    // Nothing recorded: counts are 0 and on target, shares have nothing to count.
    assert_eq!(
        row(&empty, "risk-ap-high"),
        ("0".into(), "<= 0".into(), "on target".into())
    );
    assert_eq!(row(&empty, "actions-done").2, "no data");
    assert_eq!(row(&empty, "machines-available").0, "-");
    assert!(empty.findings.is_empty());

    let mut app = fmea_app();
    // One line of Action Priority H: above the target of 0, inside the warning line of 2.
    let page = app.page("kpi", None).unwrap();
    assert_eq!(
        row(&page, "risk-ap-high"),
        ("1".into(), "<= 0".into(), "watch".into())
    );
    run_ok(
        &mut app,
        r#"add-action q-0017 "Add flow sensor" --type=process --responsible=me --due=2026-12-15"#,
    );
    let page = app.page("kpi", None).unwrap();
    assert_eq!(
        row(&page, "actions-done"),
        ("0%".into(), ">= 90%".into(), "off target".into())
    );
    assert!(
        page.findings[0].items[0].contains("Actions done: 0% against >= 90% (0 of 1 actions done)")
    );
    let action = app.page("actions", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    run_ok(&mut app, &format!("set-action-status {action} completed"));
    let page = app.page("kpi", None).unwrap();
    assert_eq!(row(&page, "actions-done").2, "on target");
    assert_eq!(
        row(&page, "actions-validated"),
        ("0%".into(), ">= 90%".into(), "off target".into())
    );
    let tally = |page: &Page, label: &str| {
        page.kpis
            .iter()
            .find(|kpi| kpi.label == label)
            .unwrap()
            .value
            .clone()
    };
    assert_eq!(
        ["On target", "Watch", "Off target", "No data"]
            .iter()
            .map(|label| tally(&page, label).parse::<usize>().unwrap())
            .sum::<usize>(),
        crate::kpi_model::CATALOGUE.len()
    );

    // A KPI shows how it is counted and which records it counts.
    let detail = app
        .page("kpi", Some("actions-validated"))
        .unwrap()
        .detail
        .unwrap();
    assert!(detail.fields[0]
        .1
        .plain()
        .contains("newest validation says effective"));
    assert!(detail.fields[2].1.plain().contains(&action));
    assert!(detail.fields[3].1.plain().contains("the starting target"));
    assert!(app.page("kpi", Some("nothing")).is_err());

    // A target is set, never changed: the newest counts, and the page says which set it.
    assert!(run_ok(&mut app, "set-kpi-target risk-ap-high 1").contains("created kpi.target"));
    let page = app.page("kpi", Some("risk-ap-high")).unwrap();
    assert_eq!(
        row(&page, "risk-ap-high"),
        ("1".into(), "<= 1".into(), "on target".into())
    );
    assert!(page.detail.unwrap().fields[3].1.plain().contains("set by"));
    for (line, expected) in [
        ("set-kpi-target nothing 1", "not a KPI"),
        ("set-kpi-target risk-ap-high -1", "0 or more"),
        ("set-kpi-target risk-ap-high many", "0 or more"),
        ("set-kpi-target actions-done 101", "at most 100"),
        (
            "set-kpi-target actions-done 80 --warning=90",
            "warning line must be at or below",
        ),
        ("set-kpi-target actions-done 50", "give --warning as well"),
        ("set-kpi-target risk-ap-high 3 --warning=2", "at or above"),
    ] {
        assert!(run_rejected(&mut app, line).contains(expected), "{line}");
    }
    assert_eq!(
        run_line(&mut app, "set-kpi-target actions-done").exit_code,
        cli::USAGE_EXIT_CODE
    );
    run_ok(&mut app, "set-kpi-target actions-done 50 --warning=40");
    assert_eq!(
        row(&app.page("kpi", None).unwrap(), "actions-done").1,
        ">= 50%"
    );

    // The form of "Set target" starts from the target in force.
    let form = app
        .easy_form(Some("actions-done"), "Set target", false)
        .unwrap();
    assert_eq!(form.verb, "set-kpi-target");
    let fields = form.fields();
    assert_eq!(fields[0].default, "50");
    assert_eq!(fields[1].default, "40");
    assert!(app.easy_form(None, "Set target", false).is_err());
    assert!(app.easy_form(Some("q-0001"), "Set target", false).is_err());
}

#[test]
fn the_easy_view_covers_machines_production_maintenance_and_kpis() {
    use crate::view_model::EASY_AREAS;
    let mut app = DemoApp::new();
    // Every area answers, even with nothing recorded, and the risk list is the first.
    assert_eq!(EASY_AREAS.len(), 9);
    for (area, _) in EASY_AREAS {
        let sheet = app.easy_area_sheet(area, None).unwrap();
        assert!(!sheet.hint.is_empty(), "{area}");
    }
    assert!(app.easy_area_sheet("nowhere", None).is_err());
    let kpis = app.easy_area_sheet("kpi", None).unwrap();
    assert_eq!(kpis.table.rows.len(), crate::kpi_model::CATALOGUE.len());
    assert_eq!(kpis.selected.as_deref(), Some("risk-ap-high"));
    assert_eq!(
        kpis.buttons.iter().map(|b| b.label).collect::<Vec<_>>(),
        ["Set target"]
    );
    assert!(kpis.buttons[0].form.is_some());

    run_ok(
        &mut app,
        r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#,
    );
    run_ok(
        &mut app,
        r#"add-production-order "Housing run" --product=Housing --quantity=500 --due=2026-12-20 --machine=asset-0001"#,
    );
    run_ok(
        &mut app,
        r#"add-maintenance "Oil change" --machine=asset-0001 --kind=preventive --planned=2026-12-10"#,
    );
    let machines = app.easy_area_sheet("operations", None).unwrap();
    assert_eq!(machines.selected.as_deref(), Some("asset-0001"));
    let labels = |sheet: &crate::view_model::Worksheet| {
        sheet.buttons.iter().map(|b| b.label).collect::<Vec<_>>()
    };
    assert_eq!(labels(&machines), ["New order", "New maintenance"]);
    // The line is told in plain words, one field for each column of the list.
    let detail = machines.detail.unwrap();
    assert!(detail.fields.iter().any(|(name, _)| name == "Machine"));

    let production = app.easy_area_sheet("production", None).unwrap();
    assert_eq!(
        labels(&production),
        ["New order", "Report production", "Order status"]
    );
    let order = production.selected.clone().unwrap();
    // The buttons ask for the forms of the page buttons, for the line selected.
    let form = production.buttons[1].form.as_ref().unwrap();
    assert_eq!(form.verb, "report-production");
    assert!(form.template().contains(&order));
    // A line that is not in the list falls back to the first one.
    assert_eq!(
        app.easy_area_sheet("production", Some("nope"))
            .unwrap()
            .selected,
        Some(order)
    );
    let upkeep = app.easy_area_sheet("maintenance", None).unwrap();
    assert_eq!(labels(&upkeep), ["New maintenance", "Maintenance status"]);
}

#[test]
fn a_claim_is_worked_through_ten_steps_and_closed_with_lessons() {
    use crate::view_model::Cell;
    let mut app = DemoApp::new();
    let empty = app.page("claims", None).unwrap();
    assert!(empty.tables[0].rows.is_empty());
    assert!(empty.findings[0].title.contains("no claim yet"));

    assert_eq!(
        run_line(&mut app, "add-claim").exit_code,
        cli::USAGE_EXIT_CODE
    );
    assert!(
        run_rejected(&mut app, "add-claim Rattle --received=2026-12-01")
            .contains("--customer is required")
    );
    assert!(run_rejected(
        &mut app,
        "add-claim Rattle --customer=Acme --received=1.12.2026"
    )
    .contains("YYYY-MM-DD"));
    assert!(run_rejected(
        &mut app,
        "add-claim Rattle --customer=Acme --received=2026-12-01 --value=lots"
    )
    .contains("number"));
    run_ok(
        &mut app,
        r#"add-claim Rattle --customer=Acme --received=2026-12-01 --product=Housing --quantity=40 --value=8000 --description="Rattles when shaken""#,
    );
    let list = app.page("claims", None).unwrap();
    let claim = list.tables[0].rows[0].id.clone();
    assert_eq!(list.tables[0].rows.len(), 1);
    assert!(list.tables[0].rows[0]
        .cells
        .iter()
        .any(|cell| matches!(cell, Cell::Text(text) if text.ends_with("0 of 10"))));
    assert!(list.tables[0].rows[0]
        .cells
        .iter()
        .any(|cell| matches!(cell, Cell::Pill(text, _) if text == "new")));

    // The claim picked shows its ten steps, its team, its causes and what to do next.
    let page = app.page("claims", Some(&claim)).unwrap();
    assert_eq!(page.tables.len(), 3);
    assert_eq!(page.tables[1].rows.len(), 10);
    assert!(page
        .findings
        .iter()
        .any(|finding| finding.title.starts_with("next: step 1-1")));
    assert!(page
        .findings
        .iter()
        .any(|finding| finding.title.contains("Ishikawa")));
    // A step's row selects its claim too.
    let step_row = page.tables[1].rows[0].id.clone();
    assert!(app.page("claims", Some(&step_row)).is_ok());
    // The claim page leads to the activities traced to it.
    assert!(page
        .actions
        .iter()
        .any(|action| action.command == format!("page activity --select={claim}")));
    assert!(app.page("claims", Some("nope")).is_err());

    // A step moves through its statuses; the same status again, or an unknown one, is refused.
    assert!(run_ok(
        &mut app,
        &format!("set-claim-step {claim} 1-1 done --responsible=Ana --evidence=photo-1")
    )
    .contains("1 of 10 steps finished"));
    assert!(
        run_rejected(&mut app, &format!("set-claim-step {claim} 1-1 done")).contains("already")
    );
    assert!(
        run_rejected(&mut app, &format!("set-claim-step {claim} 9-9 done")).contains("not a step")
    );
    assert!(
        run_rejected(&mut app, &format!("set-claim-step {claim} 1-2 late")).contains("not allowed")
    );
    assert!(
        run_rejected(&mut app, &format!("set-claim-step {claim} 1-2 skipped")).contains("reason")
    );
    assert!(run_rejected(
        &mut app,
        &format!("set-claim-step {claim} 1-2 done --due=soon")
    )
    .contains("YYYY-MM-DD"));
    run_ok(
        &mut app,
        &format!(r#"set-claim-step {claim} 1-2 skipped --note="no drawing for this part""#),
    );
    run_ok(&mut app, &format!("set-claim-step {claim} 1-3 in_progress"));
    let page = app.page("claims", Some(&claim)).unwrap();
    assert!(page
        .findings
        .iter()
        .any(|finding| finding.title.contains("no one is responsible")));
    assert!(page.tables[0].rows[0]
        .cells
        .iter()
        .any(|cell| matches!(cell, Cell::Pill(text, _) if text == "in progress")));

    // The plan needs a cause, and a cause is well formed; the 8D follows the plan.
    assert!(run_rejected(&mut app, &format!("set-claim-step {claim} 3-2 done")).contains("cause"));
    assert!(run_rejected(&mut app, &format!("set-claim-step {claim} 3-3 done")).contains("3-2"));
    let cause = format!(
        r#"add-claim-cause {claim} "Rattle" --cause="Loose rivet" --action="Torque check""#
    );
    assert!(run_rejected(&mut app, &format!("{cause} --category=method")).contains("--severity"));
    assert!(run_rejected(
        &mut app,
        &format!("{cause} --category=method --severity=11")
    )
    .contains("1 to 10"));
    assert!(
        run_rejected(&mut app, &format!("{cause} --category=luck --severity=5"))
            .contains("not allowed")
    );
    run_ok(
        &mut app,
        &format!("{cause} --category=method --severity=7 --focus=yes"),
    );
    let page = app.page("claims", Some(&claim)).unwrap();
    assert_eq!(page.tables[2].rows.len(), 1);
    run_ok(
        &mut app,
        &format!("add-claim-member {claim} Ana --role=Lead --department=Quality"),
    );
    assert!(run_rejected(
        &mut app,
        &format!("add-claim-member {claim} Ana --role=Lead")
    )
    .contains("already"));
    // The team is told in the detail of the claim.
    let detail = app.page("claims", Some(&claim)).unwrap().detail.unwrap();
    assert!(detail.fields.iter().any(|(name, cell)| name == "Team"
        && matches!(cell, Cell::Text(text) if text == "Ana (Lead, Quality)")));

    // Closing needs every other step finished and the lessons.
    assert_eq!(
        run_line(&mut app, &format!("close-claim {claim}")).exit_code,
        cli::USAGE_EXIT_CODE
    );
    assert!(
        run_rejected(&mut app, &format!("close-claim {claim} Check the rivets"))
            .contains("steps not finished")
    );
    assert!(
        run_rejected(&mut app, &format!("set-claim-step {claim} end done")).contains("close-claim")
    );
    for step in ["1-3", "2-1", "2-2", "2-3", "3-1", "3-2", "3-3"] {
        run_ok(&mut app, &format!("set-claim-step {claim} {step} done"));
    }
    // The button forms: the step picked is the next one, and they know the claim.
    let form = app.easy_form(Some(&claim), "Claim cause", false).unwrap();
    assert_eq!(form.verb, "add-claim-cause");
    assert!(form.template().contains(&claim));
    let sheet = app.easy_area_sheet("claims", None).unwrap();
    // Its steps are told line by line in the easy view.
    let told = sheet.detail.as_ref().unwrap();
    assert_eq!(
        told.fields
            .iter()
            .filter(|(name, _)| name.starts_with("Step "))
            .count(),
        10
    );
    assert_eq!(
        sheet.buttons.iter().map(|b| b.label).collect::<Vec<_>>(),
        [
            "New claim",
            "Step status",
            "Claim cause",
            "Add member",
            "Close claim"
        ]
    );
    assert!(sheet.buttons.iter().all(|b| b.form.is_some()));
    assert!(app
        .close_claim(&claim, "  ")
        .unwrap_err()
        .contains("lessons"));
    assert!(run_ok(
        &mut app,
        &format!(r#"close-claim {claim} "Check the rivet torque at the line""#)
    )
    .contains("is closed"));

    // A closed claim changes no more.
    let page = app.page("claims", Some(&claim)).unwrap();
    assert!(page.tables[0].rows[0]
        .cells
        .iter()
        .any(|cell| matches!(cell, Cell::Pill(text, _) if text == "closed")));
    assert!(page
        .detail
        .unwrap()
        .fields
        .iter()
        .any(|(name, _)| name == "Lessons learned"));
    assert!(run_rejected(&mut app, &format!("set-claim-step {claim} 1-1 open")).contains("closed"));
    assert!(
        run_rejected(&mut app, &format!("{cause} --category=man --severity=3")).contains("closed")
    );
    assert!(run_rejected(&mut app, &format!("close-claim {claim} again")).contains("already"));
    assert!(app.easy_form(Some(&claim), "Step status", false).is_err());
    // A new claim can still be made from the same screen.
    assert!(app.easy_form(Some(&claim), "New claim", false).is_ok());
}

#[test]
fn the_activity_graph_shows_what_stands_out_and_traces_a_period_to_a_claim() {
    use crate::view_model::Cell;
    let mut app = DemoApp::new();
    let empty = app.page("activity", None).unwrap();
    assert!(empty.charts.is_empty() && empty.tables[0].rows.is_empty());
    assert!(empty.findings[0].title.contains("no activity yet"));

    assert_eq!(
        run_line(&mut app, "add-activity").exit_code,
        cli::USAGE_EXIT_CODE
    );
    assert!(
        run_rejected(&mut app, "add-activity Start --date=2026-11-05")
            .contains("--kind is required")
    );
    assert!(run_rejected(
        &mut app,
        "add-activity Start --kind=running --date=5.11.2026"
    )
    .contains("YYYY-MM-DD"));
    assert!(run_rejected(
        &mut app,
        "add-activity Start --kind=running --date=2026-11-05 --scrap=-3"
    )
    .contains("number"));
    assert!(run_rejected(
        &mut app,
        "add-activity Start --kind=running --date=2026-11-05 --machine=asset-0009"
    )
    .contains("not registered equipment"));
    run_ok(
        &mut app,
        r#"register-asset --identity-label="Line L-1" --asset-class=machine --serial-number=L1"#,
    );
    for line in [
        "add-activity Start-up --kind=start_up --date=2026-11-05 --produced=300 --scrap=6 --machine=asset-0001",
        "add-activity Running --kind=running --date=2026-11-06 --produced=300 --scrap=3 --machine=asset-0001",
        r#"add-activity "Thread change" --kind=tool_change --date=2026-11-06 --produced=100 --scrap=40 --machine=asset-0001"#,
        "add-activity Running --kind=running --date=2026-11-07 --produced=300 --scrap=3 --machine=asset-0001",
        r#"add-activity "Thread change" --kind=tool_change --date=2026-11-07 --produced=100 --scrap=30 --machine=asset-0001"#,
        "add-activity Running --kind=running --date=2026-11-08 --produced=300 --scrap=3",
    ] {
        run_ok(&mut app, line);
    }
    let page = app.page("activity", None).unwrap();
    assert_eq!(page.tables[0].rows.len(), 6);
    // Two charts: made and scrapped at each activity, and the share of scrap with what stands out.
    assert_eq!(page.charts.len(), 2);
    assert_eq!(page.charts[0].bars.len(), 2);
    assert_eq!(page.charts[0].places(), 6);
    assert_eq!(page.charts[0].labels[0], "11-05");
    assert_eq!(page.charts[1].flagged, vec![2, 4]);
    let titles = page
        .findings
        .iter()
        .map(|finding| finding.title.as_str())
        .collect::<Vec<_>>();
    assert!(
        titles.contains(&"activities whose scrap stands out"),
        "{titles:?}"
    );
    assert!(titles.contains(&"activity kinds that go with scrap"));
    let kinds = page
        .findings
        .iter()
        .find(|finding| finding.title.starts_with("activity kinds"))
        .unwrap();
    assert!(kinds.items[0].starts_with("tool change: 2 activities"));
    assert!(page.tables[0].rows[2]
        .cells
        .iter()
        .any(|cell| matches!(cell, Cell::Pill(text, _) if text == "28.6%")));
    let text = crate::view_model::render_text(&page);
    assert!(text.contains("Made (#)") && text.contains("11-06"));

    // The same figures are KPIs, and a KPI that is off target is on the command center.
    let yield_kpi = app.page("kpi", Some("first-pass-yield")).unwrap();
    let detail = yield_kpi.detail.unwrap();
    assert!(detail
        .fields
        .iter()
        .any(|(_, cell)| matches!(cell, Cell::Text(text) if text.contains("good of"))));
    let home = app.page("home", None).unwrap();
    assert!(home
        .tables
        .iter()
        .flat_map(|table| &table.rows)
        .any(|row| row.id == "scrap-stands-out"));

    // A claim traces the activities of a period; another claim keeps what it has.
    run_ok(
        &mut app,
        "add-claim Rattle --customer=Acme --received=2026-11-20",
    );
    let claim = app.page("claims", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    assert!(run_rejected(
        &mut app,
        &format!("trace-claim {claim} --from=2026-11-07 --to=2026-11-06")
    )
    .contains("after"));
    assert!(run_rejected(
        &mut app,
        &format!("trace-claim {claim} --from=2026-12-01 --to=2026-12-02")
    )
    .contains("no activity"));
    assert!(run_rejected(
        &mut app,
        "trace-claim nope --from=2026-11-06 --to=2026-11-07"
    )
    .contains("not a claim"));
    assert!(run_ok(
        &mut app,
        &format!("trace-claim {claim} --from=2026-11-06 --to=2026-11-07")
    )
    .contains("4 activities traced"));
    assert!(run_ok(
        &mut app,
        &format!("trace-claim {claim} --from=2026-11-05 --to=2026-11-08 --machine=asset-0001")
    )
    .contains("1 activities traced"));
    let traced = app.page("activity", Some(&claim)).unwrap();
    assert_eq!(traced.tables[0].rows.len(), 5);
    assert!(traced.tables[0].title.contains("traced to"));
    assert!(traced
        .findings
        .iter()
        .any(|finding| finding.title.starts_with("traced to")));
    // An order, a machine, an activity or nothing known as a scope.
    assert_eq!(
        app.page("activity", Some("asset-0001")).unwrap().tables[0]
            .rows
            .len(),
        5
    );
    assert!(app.page("activity", Some("nope")).is_err());

    // The buttons ask for forms; the easy view lists the same activities.
    assert!(app.easy_form(None, "New activity", false).is_ok());
    assert!(app.easy_form(Some(&claim), "Trace to claim", false).is_ok());
    let sheet = app.easy_area_sheet("activity", None).unwrap();
    assert_eq!(
        sheet.buttons.iter().map(|b| b.label).collect::<Vec<_>>(),
        ["New activity", "Trace to claim"]
    );
    assert_eq!(sheet.charts.len(), 2);
    assert_eq!(sheet.table.rows.len(), 6);
}

#[test]
fn the_easy_view_charts_spc_values_and_lists_gage_studies() {
    let mut app = quality_app();
    // SPC with nothing recorded lists nothing and offers no task; MSA always offers a study.
    let empty = app.easy_area_sheet("spc", None).unwrap();
    assert!(empty.table.rows.is_empty() && empty.buttons.is_empty() && empty.charts.is_empty());
    let msa = app.easy_area_sheet("msa", None).unwrap();
    assert_eq!(
        msa.buttons.iter().map(|b| b.label).collect::<Vec<_>>(),
        ["New study"]
    );
    assert!(msa.buttons[0].form.is_some());

    for value in ["24", "25", "23", "26", "24", "25", "27", "24", "25", "26"] {
        run_ok(
            &mut app,
            &format!("record-value q-0012 {value} --basis=measured --reference=gauge"),
        );
    }
    let sheet = app.easy_area_sheet("spc", None).unwrap();
    assert_eq!(sheet.selected.as_deref(), Some("q-0012"));
    // The charts of the page come along, to be drawn between the list and the buttons.
    assert_eq!(sheet.charts.len(), 2);
    assert_eq!(sheet.buttons.len(), 1);
    let form = sheet.buttons[0].form.as_ref().unwrap();
    assert_eq!(form.verb, "record-value");
    assert!(form.template().contains("q-0012"));
    // The line in plain words has the capability the page works out.
    let detail = sheet.detail.unwrap();
    assert!(detail.fields.iter().any(|(name, _)| name == "Cpk"));
}

#[test]
fn the_menu_counts_what_it_holds_and_the_timeline_has_recent_changes() {
    let mut app = DemoApp::new();
    // Nothing recorded: no number beside any entry, and no change to show.
    assert!(app.menu_counts().is_empty());
    assert!(app.recent_changes(10).is_empty());

    run_ok(
        &mut app,
        r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#,
    );
    run_ok(
        &mut app,
        r#"add-production-order "Housing run" --product=Housing --quantity=500 --due=2026-12-20 --machine=asset-0001"#,
    );
    assert_eq!(app.menu_counts(), [("Operations", 1), ("Production", 1)]);
    let changes = app.recent_changes(10);
    assert!(!changes.is_empty());
    // Oldest first, the newest last, and operations records have a layer of their own.
    assert!(changes
        .windows(2)
        .all(|pair| pair[0].position < pair[1].position));
    assert_eq!(changes.last().unwrap().layer, "operations");
    assert_eq!(
        changes.last().unwrap().position,
        app.history_last_position()
    );
    // Only the latest are kept.
    assert_eq!(app.recent_changes(1).len(), 1);
}
