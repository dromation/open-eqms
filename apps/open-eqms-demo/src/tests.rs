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
    created[0]
        .trim()
        .split_whitespace()
        .next()
        .unwrap()
        .to_owned()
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
fn application_layers_do_not_bypass_runtime_engine_apis() {
    let app_layer_sources = [
        ("asset_model.rs", include_str!("asset_model.rs")),
        ("authorization.rs", include_str!("authorization.rs")),
        ("cli.rs", include_str!("cli.rs")),
        ("clock.rs", include_str!("clock.rs")),
        ("crypto.rs", include_str!("crypto.rs")),
        (
            "event_query_adapter.rs",
            include_str!("event_query_adapter.rs"),
        ),
        ("ids.rs", include_str!("ids.rs")),
        ("journal.rs", include_str!("journal.rs")),
        ("main.rs", include_str!("main.rs")),
        ("outcome.rs", include_str!("outcome.rs")),
        ("presentation.rs", include_str!("presentation.rs")),
        ("quality_model.rs", include_str!("quality_model.rs")),
        (
            "scenario/characteristics.rs",
            include_str!("scenario/characteristics.rs"),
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
