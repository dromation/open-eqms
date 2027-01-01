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
    // A process number comes round again: what an earlier run of the same number left (the
    // database beside a journal) would be taken for this run's.
    static CLEARED: std::sync::Once = std::sync::Once::new();
    let mine = format!("open-eqms-demo-test-{}-", std::process::id());
    CLEARED.call_once(|| {
        for entry in std::fs::read_dir(std::env::temp_dir())
            .into_iter()
            .flatten()
            .flatten()
        {
            if entry.file_name().to_string_lossy().starts_with(&mine) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    });
    std::env::temp_dir().join(format!("{mine}{name}.journal"))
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

    assert_eq!(without_times(&journal), vec![command(&["register-asset"])]);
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
    assert_eq!(app.object_count(), 0, "what cannot be recorded is not done");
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

pub(crate) const QUALITY_SCENARIO: &str = r#"define-level System 1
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

/// Runs a line. What is made to be sent is made for the owner unless the line says for whom;
/// that a command has to say it is tested apart.
fn run_line(app: &mut DemoApp, line: &str) -> cli::CommandOutput {
    let mut args = cli::split_command_line(line).unwrap();
    if cli::is_sent_out(&args) && !args.iter().any(|arg| arg.starts_with("--for=")) {
        args.push("--for=owner".to_owned());
    }
    cli::run_command(app, &args)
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
    assert_eq!(without_times(&journal).len(), 2);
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
    // Every source file is read from the folder, so a new one cannot be forgotten. Left out:
    // the stores themselves, which are what the other files may not reach into, and these tests.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources = BTreeMap::new();
    let mut folders = vec![root.clone()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let name = path
                    .strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                if name != "storage.rs" && name != "tests.rs" {
                    sources.insert(name, std::fs::read_to_string(&path).unwrap());
                }
            }
        }
    }
    for known in ["lib.rs", "scenario/characteristics/pages/charts.rs"] {
        assert!(sources.contains_key(known), "{known} was not read");
    }

    // The same letters with another meaning: the objects of a PDF file, the `world.objects`
    // of the shared container, the inside of an encoded word of a mail.
    const OTHER_MEANING: [(&str, &str); 4] = [
        ("container_import.rs", ".objects"),
        ("email_import.rs", "inner."),
        ("pdf_read.rs", ".objects"),
        ("scenario/characteristics/container.rs", ".objects"),
    ];
    for (file_name, source) in &sources {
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
            let found = source.contains(forbidden);
            if OTHER_MEANING.contains(&(file_name.as_str(), forbidden)) {
                assert!(
                    found,
                    "{file_name} no longer needs its exception for {forbidden}"
                );
            } else {
                assert!(
                    !found,
                    "{file_name} bypasses an engine boundary with {forbidden}"
                );
            }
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

/// The demo store hashes SPEC-003 Canonical Transaction Content, as every store has to.
#[test]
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

    assert!(run_rejected(&mut app, "page nowhere").contains("there is no page nowhere"));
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
fn a_sipoc_process_map_is_drawn_and_a_turtle_is_not() {
    let mut app = DemoApp::new();
    run_ok(&mut app, r#"add-record business-process "Moulding""#);
    let process = app.page("processes", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    run_ok(
        &mut app,
        &format!(r#"add-record process-map "Turtle" --kind=turtle --process={process}"#),
    );
    assert!(app.page("processmapping", None).unwrap().charts.is_empty());
    run_ok(
        &mut app,
        &format!(
            r#"add-record process-map "Moulding" --kind=sipoc --process={process} --suppliers="Resin supplier; Tool shop" --inputs="Granulate, drawing""#
        ),
    );
    let text = run_ok(&mut app, "page processmapping");
    assert!(text.contains(
        "    Suppliers: Resin supplier; Tool shop\n    Inputs: Granulate; drawing\n    Process: Moulding\n    Outputs: -\n    Customers: -\n"
    ), "{text}");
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
    assert!(why.contains("8D reports: 2 (all) | With 5 Why: 1 (at least one why) | Checked at Gemba: 0 (whys seen at the place) | Root cause named: 1 (a PFMEA cause) | Root cause AP H: 1 (still high priority)"));
    assert_eq!(
        words(&why, "q-0018"),
        "q-0018 Soft parts at customer [in_progress] q-0016 2 Why too hot? Pump failed q-0017 Cooling pump failure [H]"
    );
    assert!(why.contains("    Why 1: Why soft? Quench too hot [not checked at the Gemba]\n    Why 2: Why too hot? Pump failed [not checked at the Gemba]\n    Root cause: q-0017 Cooling pump failure [process]: S7 O6 D8, RPN 336 (Very High), AP H\n    Actions on it: none\n"));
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
    assert!(ishikawa.contains(
        "  Fishbone of 8D q-0018\n    Problem: Soft parts at customer\n    Man: -\n    Machine: Pump wear; Worn impeller\n"
    ));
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

    // Search: identity, or words in the texts, through the Query Engine.
    let found = app.workspace_search("Valve stuck", None).unwrap();
    assert_eq!(found.tables[0].rows[0].id, "q-0018");
    let found = app.workspace_search("q-0012", None).unwrap();
    assert_eq!(found.tables[0].rows.len(), 1);
    // Part of a text, in any case and in any order, finds it; every word has to be there.
    let found = app.workspace_search("STUCK valve", None).unwrap();
    assert!(found.tables[0].rows.iter().any(|row| row.id == "q-0018"));
    assert!(app.workspace_search("Valve zzz", None).unwrap().tables[0]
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
        .find(|form| form.verb == "add-equipment")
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
        crate::view_model::Cell::Text(text) if text.contains("1 characteristic whose Ppk is falling")
    )));
}

#[test]
fn a_wrong_value_stays_in_the_history_and_counts_no_more() {
    let mut lines = Vec::new();
    let mut app = quality_app();
    let mut run = |app: &mut DemoApp, line: &str| {
        lines.push(line.to_owned());
        run_ok(app, line)
    };
    for value in ["24", "25", "250", "26"] {
        run(
            &mut app,
            &format!("record-value q-0012 {value} --basis=measured --reference=gauge"),
        );
    }
    let values_of = |app: &mut DemoApp| app.page("spc", Some("q-0012")).unwrap();
    let kpi = |page: &crate::view_model::Page, label: &str| {
        page.kpis
            .iter()
            .find(|kpi| kpi.label == label)
            .unwrap()
            .value
            .clone()
    };
    assert_eq!(kpi(&values_of(&mut app), "Values"), "4");

    // Without a reason, or of a value that is not there, nothing is marked.
    assert!(run_rejected(&mut app, "mark-value-wrong q-0012 3").contains("--reason"));
    assert!(
        run_rejected(&mut app, "mark-value-wrong q-0012 9 --reason=x").contains("no value no. 9")
    );

    // A value in the middle: the current value stays what it was.
    let said = run(
        &mut app,
        r#"mark-value-wrong q-0012 3 --reason="a zero too many""#,
    );
    assert_eq!(said.trim(), "marked value no. 3 (250) of q-0012 as wrong");
    let page = values_of(&mut app);
    assert_eq!(kpi(&page, "Values"), "3");
    assert_eq!(kpi(&page, "Mean"), "25");
    let listed = &page.tables[1];
    assert_eq!(listed.title, "Recorded values");
    assert_eq!(listed.rows.len(), 4);
    assert!(listed
        .rows
        .iter()
        .any(|row| row.cells.iter().any(|cell| matches!(
            cell,
            crate::view_model::Cell::Pill(text, _) if text == "wrong: a zero too many"
        ))));
    assert!(
        run_rejected(&mut app, "mark-value-wrong q-0012 3 --reason=x").contains("already marked")
    );

    // The latest value: the one before it that counts is current again (not the wrong 250).
    let said = run(&mut app, "mark-value-wrong q-0012 4 --reason=typed");
    assert!(said.contains("the current value is now 25"), "{said}");
    let history = run_ok(&mut app, "value-history q-0012");
    assert!(history.contains("value 250 (measured: gauge)  [no. 3]  WRONG: a zero too many"));
    assert!(history.contains("value 26 (measured: gauge)  [no. 4]  WRONG: typed"));

    // The numbers stay as they were: a new value is the fifth.
    run(
        &mut app,
        "record-value q-0012 27 --basis=measured --reference=gauge",
    );
    assert!(run_ok(&mut app, "value-history q-0012").contains("[no. 5]"));
    assert_eq!(kpi(&values_of(&mut app), "Values"), "3");
    let statistics = run_ok(&mut app, "show-statistics");
    assert!(
        statistics.contains("numeric 3: min 24 max 27"),
        "{statistics}"
    );

    // The journal gives the same state again.
    let mut restored = quality_app();
    for line in &lines {
        run_ok(&mut restored, line);
    }
    assert_eq!(
        run_ok(&mut restored, "value-history q-0012"),
        run_ok(&mut app, "value-history q-0012")
    );
    assert_eq!(restored.transaction_count(), app.transaction_count());

    // With every value wrong, the assignment has none.
    for number in ["1", "2", "5"] {
        run_ok(
            &mut app,
            &format!("mark-value-wrong q-0012 {number} --reason=probe"),
        );
    }
    assert!(app.page("spc", Some("q-0012")).is_err());
    let characteristics = run_ok(&mut app, "workspace q-0012");
    assert!(!characteristics.contains("value 27,"), "{characteristics}");
}

/// The way to it in the window and in the browser: a button of the SPC page, with a form that
/// lists the values.
#[test]
fn a_wrong_value_is_picked_on_the_spc_page() {
    let mut app = quality_app();
    // Nothing recorded, nothing to offer.
    assert!(app.easy_form(Some("q-0012"), "Wrong value", false).is_err());
    for value in ["24", "25"] {
        run_ok(
            &mut app,
            &format!("record-value q-0012 {value} --basis=measured --reference=gauge"),
        );
    }
    let page = app.page("spc", Some("q-0012")).unwrap();
    let action = page
        .actions
        .iter()
        .find(|action| action.label == "Wrong value")
        .expect("the button");
    assert_eq!(
        crate::actions::action_click(&action.command),
        crate::actions::ActionClick::Form("Wrong value")
    );
    let form = app.easy_form(Some("q-0012"), "Wrong value", false).unwrap();
    let line = form
        .command_line(&["2".to_owned(), "a slip".to_owned()])
        .unwrap();
    assert_eq!(line, r#"mark-value-wrong q-0012 2 --reason="a slip""#);
    run_ok(&mut app, &line);
    // The easy view offers it on the values as well.
    let sheet = app.easy_area_sheet("spc", Some("q-0012")).unwrap();
    assert!(sheet
        .buttons
        .iter()
        .any(|button| button.label == "Wrong value" && button.form.is_some()));
}

#[test]
fn counts_with_a_sample_size_are_drawn_on_p_np_and_u_charts() {
    let mut app = quality_app();
    let record = |app: &mut DemoApp, value: &str, of: &str| {
        run_ok(
            app,
            &format!("record-value q-0012 {value} --basis=measured --reference=count{of}"),
        )
    };
    for count in ["3", "5", "4", "6", "2"] {
        record(&mut app, count, " --of=100");
    }
    // Samples of one size: the np chart plots the numbers, the p chart the shares.
    let numbers = app.page("spc-np", Some("q-0012")).unwrap();
    assert_eq!(numbers.charts[0].title, "Defective units in a sample");
    assert_eq!(numbers.charts[0].points, vec![3.0, 5.0, 4.0, 6.0, 2.0]);
    let shares = app.page("spc-p", Some("q-0012")).unwrap();
    assert_eq!(shares.charts[0].points[0], 0.03);
    assert!(shares
        .kpis
        .iter()
        .any(|kpi| kpi.foot == "not read from counts"));
    // A mean of 4 is below 5: the limits are said to be rough; five samples are preliminary.
    for title in [
        "the limits of the chart are rough",
        "the limits are preliminary",
    ] {
        assert!(shares.findings.iter().any(|f| f.title == title), "{title}");
    }
    let rate = app.page("spc-u", Some("q-0012")).unwrap();
    assert_eq!(rate.charts[0].points[1], 0.05);

    // A value without a size is left out of the chart and said so; samples of different size
    // cannot be drawn on an np chart, and the individual values are shown instead.
    record(&mut app, "9", "");
    record(&mut app, "8", " --of=200");
    let shares = app.page("spc-p", Some("q-0012")).unwrap();
    assert_eq!(shares.charts[0].points.len(), 6);
    for title in [
        "some values are not on the chart",
        "the samples differ in size",
    ] {
        assert!(shares.findings.iter().any(|f| f.title == title), "{title}");
    }
    let numbers = app.page("spc-np", Some("q-0012")).unwrap();
    assert_eq!(numbers.charts[0].title, "Individual values");

    // The size belongs to counts: not to a fraction, and it is a whole number above zero.
    for (value, of) in [("2.5", "100"), ("3", "0"), ("3", "ten")] {
        let line =
            format!("record-value q-0012 {value} --basis=measured --reference=count --of={of}");
        run_rejected(&mut app, &line);
    }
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
    assert_eq!(
        kpi("Cpk"),
        ("1.036".to_owned(), "marginal, preliminary".to_owned())
    );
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
    // Nothing is wrong; only that eight values are few is said.
    assert_eq!(page.findings.len(), 1);
    assert_eq!(page.findings[0].title, "the capability is preliminary");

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

    // Counts of defects on a c chart: the values here are whole numbers, so it is drawn, with
    // no capability read from counts and a word about few samples.
    let counted = app.page("spc-count", Some("q-0012")).unwrap();
    assert_eq!(counted.charts[0].title, "Defects counted");
    assert!(counted
        .kpis
        .iter()
        .any(|kpi| kpi.label == "Cpk" && kpi.foot == "not read from counts"));
    assert!(counted
        .findings
        .iter()
        .any(|finding| finding.title == "the limits are preliminary"));
    // Subgroups of eight (Xbar-S) need two whole subgroups; ten values make one only.
    assert_eq!(
        app.page("spc-xbars8", Some("q-0012")).unwrap().charts[0].title,
        "Individual values"
    );

    // The same page as text and as HTML.
    let text = run_ok(&mut app, "page spc --select=q-0012");
    assert!(text.contains("UCL ") && text.contains("o") && text.contains("Individual values"));
    let html =
        crate::view_model::render_start_html(&page, "/", &|id, _, _| format!("/x/{id}"), None);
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
    assert!(earlier
        .findings
        .iter()
        .all(|finding| finding.title == "the capability is preliminary"));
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
    assert_eq!(
        kpi("GRR"),
        ("12%".to_owned(), "conditional, small study".to_owned())
    );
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
        4,
        "the machine's downtime, orders and maintenance"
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
fn scrap_and_downtime_are_reported_and_shown() {
    let mut app = DemoApp::new();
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
        r#"add-production-order "Housing run" --product=Housing --quantity=100 --due=2026-12-20 --machine=asset-0001"#,
    );
    let order = app.page("production", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    run_ok(&mut app, &format!("report-production {order} 90"));

    // Scrap needs an order, a number and a reason from the list.
    for (line, expected) in [
        (format!("report-scrap {order} 0 --reason=tool"), "above 0"),
        (
            format!("report-scrap {order} many --reason=tool"),
            "whole number",
        ),
        (format!("report-scrap {order} 5"), "--reason is required"),
        (
            format!("report-scrap {order} 5 --reason=bad-luck"),
            "reason",
        ),
        ("report-scrap q-9999 5 --reason=tool".to_owned(), "q-9999"),
    ] {
        assert!(run_rejected(&mut app, &line).contains(expected), "{line}");
    }
    assert_eq!(
        run_line(&mut app, "report-scrap").exit_code,
        cli::USAGE_EXIT_CODE
    );
    run_ok(
        &mut app,
        &format!("report-scrap {order} 6 --reason=process --note=\"burrs\""),
    );
    run_ok(
        &mut app,
        &format!("report-scrap {order} 4 --reason=material"),
    );

    let production = app.page("production", None).unwrap();
    assert!(production
        .kpis
        .iter()
        .any(|kpi| kpi.label == "Scrap" && kpi.value == "10" && kpi.foot.starts_with("10%")));
    assert!(production
        .tables
        .iter()
        .any(|table| table.title == "Scrap by reason" && table.rows.len() == 2));
    let titles = production
        .findings
        .iter()
        .map(|finding| finding.title.as_str())
        .collect::<Vec<_>>();
    assert!(
        titles.contains(&"orders with more than 5 percent scrap"),
        "{titles:?}"
    );
    assert!(titles.contains(&"scrap caused by the process"));

    // Downtime needs a machine, minutes and a reason; an order must be planned on that machine.
    for (line, expected) in [
        ("report-downtime asset-0001 0 --reason=breakdown", "above 0"),
        (
            "report-downtime asset-0001 20000 --reason=breakdown",
            "at most a week",
        ),
        ("report-downtime asset-0001 30", "--reason is required"),
        (
            "report-downtime asset-0009 30 --reason=breakdown",
            "not registered",
        ),
    ] {
        assert!(run_rejected(&mut app, line).contains(expected), "{line}");
    }
    assert!(run_rejected(
        &mut app,
        &format!("report-downtime asset-0002 30 --reason=changeover --order={order}")
    )
    .contains("planned on asset-0001"));
    run_ok(
        &mut app,
        &format!("report-downtime asset-0001 45 --reason=breakdown --order={order}"),
    );
    run_ok(
        &mut app,
        "report-downtime asset-0002 15 --reason=changeover",
    );

    let operations = app.page("operations", None).unwrap();
    assert!(operations
        .kpis
        .iter()
        .any(|kpi| kpi.label == "Downtime" && kpi.value == "60"));
    let by_machine = operations
        .tables
        .iter()
        .find(|table| table.title == "Downtime by machine")
        .unwrap();
    assert_eq!(by_machine.rows[0].id, "asset-0001", "the largest first");
    // A breakdown with no corrective maintenance on record is named.
    assert!(operations.findings.iter().any(|finding| {
        finding.title == "breakdowns without a repair on record"
            && finding
                .items
                .iter()
                .any(|item| item.starts_with("asset-0001"))
    }));
    run_ok(
        &mut app,
        r#"add-maintenance "Repair press" --machine=asset-0001 --kind=corrective --planned=2026-12-09"#,
    );
    let operations = app.page("operations", Some("asset-0001")).unwrap();
    assert!(operations
        .findings
        .iter()
        .all(|finding| finding.title != "breakdowns without a repair on record"));
    assert!(operations
        .tables
        .iter()
        .any(|table| table.title.starts_with("Downtime of") && table.rows.len() == 1));

    // The buttons are forms of the same commands.
    let form = app.easy_form(Some(&order), "Report scrap", false).unwrap();
    assert_eq!(form.verb, "report-scrap");
    let line = form
        .command_line(&[
            "3".to_owned(),
            "tool".to_owned(),
            String::new(),
            String::new(),
        ])
        .unwrap();
    assert_eq!(line, format!("report-scrap {order} 3 --reason=tool"));
    let form = app
        .easy_form(Some("asset-0001"), "Report downtime", false)
        .unwrap();
    assert_eq!(form.verb, "report-downtime");
    assert_eq!(form.fields().len(), 6);
}

#[test]
fn waste_is_recorded_against_scrap_and_counted_without_double_counting() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#,
    );
    run_ok(
        &mut app,
        r#"add-production-order "Housing run" --product=Housing --quantity=100 --due=2026-12-20 --machine=asset-0001"#,
    );
    let order = app.page("production", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    // Nothing is scrapped yet.
    assert!(app.page("waste", None).unwrap().findings[0]
        .title
        .contains("no scrap reported"));
    run_ok(
        &mut app,
        &format!("report-scrap {order} 6 --reason=process"),
    );
    run_ok(
        &mut app,
        &format!("report-scrap {order} 4 --reason=material"),
    );
    let page = app.page("waste", None).unwrap();
    let scrap_ids = page.tables[0]
        .rows
        .iter()
        .map(|row| row.id.clone())
        .collect::<Vec<_>>();
    assert_eq!(scrap_ids.len(), 2);
    let kpi = |page: &crate::view_model::Page, label: &str| {
        page.kpis
            .iter()
            .find(|kpi| kpi.label == label)
            .unwrap()
            .value
            .clone()
    };
    assert_eq!(kpi(&page, "No disposition yet"), "2");
    assert!(page.findings.iter().any(|finding| finding
        .title
        .starts_with("scrap with no disposition")
        && finding.items.len() == 2));

    // Mass is measured and given, never worked out from pieces; the rest is checked.
    let (first, second) = (scrap_ids[0].clone(), scrap_ids[1].clone());
    for (line, expected) in [
        (
            format!("record-waste {first} 0 --disposition=disposal --stream=chips"),
            "above 0",
        ),
        (
            format!("record-waste {first} heavy --disposition=disposal --stream=chips"),
            "number of kg",
        ),
        (
            format!("record-waste {first} 5 --stream=chips"),
            "--disposition is required",
        ),
        (
            format!("record-waste {first} 5 --disposition=burn --stream=chips"),
            "disposition",
        ),
        (
            format!("record-waste {first} 5 --disposition=disposal"),
            "--stream is required",
        ),
        (
            format!(
                "record-waste {first} 5 --disposition=rework --stream=housings --contractor=Acme"
            ),
            "stays in the plant",
        ),
        (
            format!("record-waste {order} 5 --disposition=disposal --stream=chips"),
            "not a scrap report",
        ),
    ] {
        assert!(run_rejected(&mut app, &line).contains(expected), "{line}");
    }
    assert_eq!(
        run_line(&mut app, "record-waste").exit_code,
        cli::USAGE_EXIT_CODE
    );

    run_ok(
        &mut app,
        &format!("record-waste {first} 12.5 --disposition=disposal --stream=\"steel chips\" --contractor=Acme"),
    );
    run_ok(
        &mut app,
        &format!("record-waste {first} 2.5 --disposition=recycle --stream=\"steel chips\" --contractor=Acme"),
    );
    run_ok(
        &mut app,
        &format!("record-waste {second} 8 --disposition=rework --stream=housings"),
    );
    let page = app.page("waste", Some(&first)).unwrap();
    assert_eq!(kpi(&page, "No disposition yet"), "0");
    // Rework stays in use and is not counted as waste leaving the plant, so not as disposal.
    assert_eq!(kpi(&page, "Leaves the plant"), "15 kg");
    assert_eq!(kpi(&page, "Stays in use"), "8 kg");
    assert_eq!(kpi(&page, "Disposed"), "83%");
    assert!(page
        .findings
        .iter()
        .any(|finding| finding.title.starts_with("most of what leaves")));
    assert!(page
        .tables
        .iter()
        .any(|table| table.title == "Mass by waste stream" && table.rows.len() == 2));
    let detail = page.detail.unwrap();
    assert!(
        detail
            .fields
            .iter()
            .filter(|(name, _)| name.starts_with("Waste "))
            .count()
            == 2
    );
    assert!(app.page("waste", Some("nothing")).is_err());

    // The button is the same form in the window and in the browser.
    let form = app.easy_form(Some(&first), "Record waste", false).unwrap();
    assert_eq!(form.verb, "record-waste");
    let line = form
        .command_line(&[
            "3".to_owned(),
            "reuse".to_owned(),
            "caps".to_owned(),
            String::new(),
        ])
        .unwrap();
    assert_eq!(
        line,
        format!("record-waste {first} 3 --disposition=reuse --stream=caps")
    );
}

#[test]
fn the_easy_view_covers_machines_production_maintenance_and_kpis() {
    use crate::view_model::EASY_AREAS;
    let mut app = DemoApp::new();
    // Every area answers, even with nothing recorded, and the home page is the first.
    assert_eq!(EASY_AREAS.len(), 10);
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
    assert_eq!(
        labels(&machines),
        [
            "New machine",
            "New order",
            "New maintenance",
            "Report downtime"
        ]
    );
    // The line is told in plain words, one field for each column of the list.
    let detail = machines.detail.unwrap();
    assert!(detail.fields.iter().any(|(name, _)| name == "Machine"));

    let production = app.easy_area_sheet("production", None).unwrap();
    assert_eq!(
        labels(&production),
        [
            "New order",
            "Report production",
            "Report shift",
            "Report scrap",
            "Order status",
            "Correct record"
        ]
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
            "Issue notice",
            "Record decision",
            "Close claim",
            "Correct record"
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
    // SPC with nothing recorded lists nothing; its one task is the first value, of a
    // characteristic on a part or process. MSA always offers a study.
    let empty = app.easy_area_sheet("spc", None).unwrap();
    assert!(empty.table.rows.is_empty() && empty.charts.is_empty());
    assert_eq!(
        empty.buttons.iter().map(|b| b.label).collect::<Vec<_>>(),
        ["New gauge", "Measure", "Record value"]
    );
    assert!(empty.buttons.iter().all(|button| button.form.is_some()));
    let msa = app.easy_area_sheet("msa", None).unwrap();
    assert_eq!(
        msa.buttons.iter().map(|b| b.label).collect::<Vec<_>>(),
        [
            "New study",
            "Measure study",
            "Type 1 study",
            "Attribute study",
            "New gauge"
        ]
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
    assert_eq!(
        sheet.buttons.iter().map(|b| b.label).collect::<Vec<_>>(),
        [
            "New gauge",
            "Measure",
            "Record value",
            "Wrong value",
            "PDF report"
        ]
    );
    assert_eq!(sheet.buttons[1].form.as_ref().unwrap().verb, "measure");
    let form = sheet.buttons[2].form.as_ref().unwrap();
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

#[test]
fn a_why_can_carry_its_gemba_check() {
    let mut app = fmea_app();
    run_ok(
        &mut app,
        "open-8d q-0016 \"Soft parts at customer\" --owner=QE --team=T",
    );
    // NOK: the cause is there, go one why deeper. OK: not the cause, the branch stops.
    assert!(run_ok(
        &mut app,
        "add-8d-analysis q-0018 why \"Why soft? Quench too hot\" --gemba=nok"
    )
    .contains("Gemba check NOK"));
    let page = run_ok(&mut app, "page why");
    assert!(page.contains("Checked at Gemba: 1 (whys seen at the place)"));
    assert!(page.contains(
        "    Why 1: Why soft? Quench too hot [Gemba NOK: the cause is there, ask one why deeper]\n"
    ));
    assert!(!page.contains("last why was not checked at the Gemba"));

    run_ok(
        &mut app,
        "add-8d-analysis q-0018 why \"Why too hot? Pump failed\" --gemba=ok",
    );
    let page = run_ok(&mut app, "page why");
    assert!(page.contains(
        "    Why 2: Why too hot? Pump failed [Gemba OK: not the cause, this branch stops]\n"
    ));
    assert!(page.contains("last why was OK at the Gemba: not the cause, try another branch"));

    run_ok(&mut app, "add-8d-analysis q-0018 why \"Why worn? No plan\"");
    assert!(run_ok(&mut app, "page why")
        .contains("FINDING: 1 open 8D reports whose last why was not checked at the Gemba"));

    assert!(run_rejected(
        &mut app,
        "add-8d-analysis q-0018 why \"Why?\" --gemba=maybe"
    )
    .contains("is not allowed"));
    assert!(run_rejected(
        &mut app,
        "add-8d-analysis q-0018 machine \"Pump wear\" --gemba=ok"
    )
    .contains("belongs to a why"));
    assert!(
        run_rejected(&mut app, "add-8d-analysis q-0018 why \"Why?\" --colour=red")
            .contains("unknown option")
    );
}

#[test]
fn the_failure_catalog_holds_patterns_by_area_and_meets_the_fmea() {
    let mut app = DemoApp::new();
    // Empty: every catalog page says so, and its buttons are there.
    for page in [
        "failurecatalog",
        "failurecatalogproduction",
        "failurecataloglogistics",
    ] {
        let shown = app.page(page, None).unwrap();
        assert!(
            shown.findings[0].title.contains("no failure pattern"),
            "{page}"
        );
        assert!(shown
            .actions
            .iter()
            .any(|a| a.command == "add-catalog-failure"));
    }
    run_ok(
        &mut app,
        r#"add-catalog-failure production "Tool breaks" --effect="Line stops" --cause="Wear" --severity=6"#,
    );
    run_ok(
        &mut app,
        r#"add-catalog-failure ehs "Coolant leak" --effect="Spill on the floor" --severity=9"#,
    );
    run_ok(
        &mut app,
        r#"add-catalog-failure maintenance "Bearing seizes" --effect="Machine down" --severity=7"#,
    );

    // The pages of the areas show their own patterns; the page of all shows everything.
    let all = app.page("failurecatalog", None).unwrap();
    assert_eq!(all.tables[0].rows.len(), 3);
    assert_eq!(all.tables[1].title, "By area");
    let kpi = |page: &crate::view_model::Page, label: &str| {
        page.kpis
            .iter()
            .find(|kpi| kpi.label == label)
            .unwrap()
            .value
            .clone()
    };
    assert_eq!(kpi(&all, "Patterns"), "3");
    assert_eq!(kpi(&all, "Areas covered"), "3 of 6");
    assert_eq!(kpi(&all, "Severe"), "1");
    let ehs = app.page("failurecatalogehs", None).unwrap();
    assert_eq!(ehs.tables[0].rows.len(), 1);
    assert_eq!(ehs.title, "Failure catalog: Safety & environment");
    assert!(ehs
        .findings
        .iter()
        .any(|finding| finding.title.starts_with("severe failures that no FMEA")));

    // The same failure is not entered twice in one area, but may be in another.
    assert!(run_rejected(
        &mut app,
        r#"add-catalog-failure production "TOOL BREAKS" --effect=x --severity=3"#
    )
    .contains("already in the catalog"));
    run_ok(
        &mut app,
        r#"add-catalog-failure maintenance "Tool breaks" --effect="Tool change" --severity=4"#,
    );
    // What is wrong is said, not guessed.
    for (line, expected) in [
        (
            r#"add-catalog-failure kitchen "Fire" --effect=x --severity=5"#,
            "area must be one of",
        ),
        (
            r#"add-catalog-failure production "Fire" --severity=5"#,
            "--effect is required",
        ),
        (
            r#"add-catalog-failure production "Fire" --effect=x"#,
            "--severity is required",
        ),
        (
            r#"add-catalog-failure production "Fire" --effect=x --severity=11"#,
            "1 to 10",
        ),
        (
            r#"add-catalog-failure production "Fire" --effect=x --severity=high"#,
            "1 to 10",
        ),
    ] {
        assert!(run_rejected(&mut app, line).contains(expected), "{line}");
    }

    // A selected pattern is shown in full; one of another area is not on that page.
    let id = app.page("failurecatalogehs", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    let detail = app
        .page("failurecatalogehs", Some(&id))
        .unwrap()
        .detail
        .unwrap();
    assert!(detail
        .fields
        .iter()
        .any(|(name, _)| name == "Usual severity"));
    assert!(app.page("failurecatalogproduction", Some(&id)).is_err());

    // The button asks the same questions in the window and in the browser.
    let form = app.easy_form(None, "New catalog failure", false).unwrap();
    assert_eq!(form.verb, "add-catalog-failure");
    assert_eq!(form.fields().len(), 5);
}

#[test]
fn a_catalog_failure_is_taken_into_an_fmea_and_the_catalog_knows_where_it_is_used() {
    let mut app = DemoApp::new();
    for line in QUALITY_SCENARIO.lines() {
        run_ok(&mut app, line);
    }
    run_ok(
        &mut app,
        r#"add-catalog-failure production "Water too hot" --effect="Soft parts" --severity=7"#,
    );
    let id = app.page("failurecatalog", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    assert!(app
        .page("failurecatalog", Some(&id))
        .unwrap()
        .detail
        .unwrap()
        .fields
        .iter()
        .any(|(name, cell)| name == "In an FMEA" && format!("{cell:?}").contains("not analysed")));

    // The form lists the assignments to analyse, with the pattern as the fixed first word.
    let form = app.easy_form(Some(&id), "Use in FMEA", false).unwrap();
    assert_eq!(form.verb, "use-catalog-failure");
    assert_eq!(form.fields().len(), 2);
    assert!(app.easy_form(None, "Use in FMEA", false).is_err());

    // Words and severity come from the pattern; the line remembers where it came from.
    let said = run_ok(
        &mut app,
        &format!("use-catalog-failure {id} q-0012 --effect-level=system"),
    );
    assert!(
        said.contains("Water too hot") && said.contains("S7"),
        "{said}"
    );
    let line = app.page("failuremodes", None).unwrap();
    assert!(format!("{line:?}").contains("Water too hot"));
    let page = app.page("failurecatalog", Some(&id)).unwrap();
    assert!(page.tables[0].rows[0]
        .cells
        .iter()
        .any(|cell| format!("{cell:?}").contains("used in 1")));
    assert!(page
        .kpis
        .iter()
        .any(|kpi| kpi.label == "Used in an FMEA" && kpi.value == "1 of 1"));
    assert!(page
        .findings
        .iter()
        .all(|finding| !finding.title.starts_with("severe")));

    // The same failure is not put on the same assignment twice; an unknown one is refused.
    assert!(
        run_rejected(&mut app, &format!("use-catalog-failure {id} q-0012"))
            .contains("already has failure mode")
    );
    assert!(run_rejected(&mut app, "use-catalog-failure q-0001 q-0012")
        .contains("not a failure pattern"));
    assert!(
        run_rejected(&mut app, &format!("use-catalog-failure {id} q-0004"))
            .contains("not an assignment")
    );
    assert!(run_rejected(
        &mut app,
        &format!("use-catalog-failure {id} q-0013 --effect-level=huge")
    )
    .contains("--effect-level must be one of"));
    // Another assignment takes it, at the default level.
    run_ok(&mut app, &format!("use-catalog-failure {id} q-0013"));
    let page = app.page("failurecatalog", Some(&id)).unwrap();
    assert!(page.tables[0].rows[0]
        .cells
        .iter()
        .any(|cell| format!("{cell:?}").contains("used in 2")));
}

#[test]
fn validation_tests_move_through_the_stages_and_cover_the_failure_modes() {
    let mut app = DemoApp::new();
    for line in QUALITY_SCENARIO.lines() {
        run_ok(&mut app, line);
    }
    // The page works before any test is added, with the trajectory empty.
    let page = app.page("validation", None).unwrap();
    assert!(page
        .kpis
        .iter()
        .any(|kpi| kpi.label == "Validations" && kpi.value == "0"));

    run_ok(
        &mut app,
        r#"add-catalog-failure production "Water too hot" --effect="Soft parts" --severity=9"#,
    );
    let pattern = app.page("failurecatalog", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    run_ok(&mut app, &format!("use-catalog-failure {pattern} q-0012"));
    let mode = app.page("failuremodes", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    // The severe mode is told as not named by any test.
    assert!(app
        .page("validation", None)
        .unwrap()
        .findings
        .iter()
        .any(|finding| finding.title.contains("no validation test names")));

    // The forms of the two buttons.
    assert_eq!(
        app.easy_form(None, "New validation test", false)
            .unwrap()
            .verb,
        "add-validation-test"
    );
    assert!(app.easy_form(None, "Set stage", false).is_err());

    let said = run_ok(
        &mut app,
        &format!(
            r#"add-validation-test "Thermal cycling" --kind=environmental --linked={mode} --due=2027-02-01"#
        ),
    );
    assert!(
        said.contains("Thermal cycling") && said.contains("1 lines linked"),
        "{said}"
    );
    let test = app.page("validation", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    assert_eq!(
        app.easy_form(Some(&test), "Set stage", false).unwrap().verb,
        "set-validation-stage"
    );
    let page = app.page("validation", None).unwrap();
    assert!(page
        .kpis
        .iter()
        .any(|kpi| kpi.label == "Planned" && kpi.value == "1"));
    assert!(page
        .findings
        .iter()
        .all(|finding| !finding.title.contains("no validation test names")));

    // Stages move; the status follows them and the coverage counts the Validation stage.
    run_ok(
        &mut app,
        &format!("set-validation-stage {test} concept completed"),
    );
    run_ok(
        &mut app,
        &format!("set-validation-stage {test} design in_execution"),
    );
    let page = app.page("validation", Some(&test)).unwrap();
    assert!(page
        .kpis
        .iter()
        .any(|kpi| kpi.label == "In execution" && kpi.value == "1"));
    assert!(page.detail.as_ref().unwrap().title.contains(&test));
    assert!(!page.charts.is_empty());
    run_ok(
        &mut app,
        &format!("set-validation-stage {test} verification overdue"),
    );
    assert!(app
        .page("validation", None)
        .unwrap()
        .findings
        .iter()
        .any(|finding| finding.title.contains("overdue stage")));
    run_ok(
        &mut app,
        &format!("set-validation-stage {test} validation completed"),
    );
    assert!(
        format!("{:?}", app.page("validation", None).unwrap().tables).contains("1 of 1 (100%)")
    );
    for stage in [
        "concept",
        "design",
        "prototype",
        "verification",
        "validation",
        "release",
    ] {
        let _ = app.set_validation_stage(&test, stage, "completed");
    }
    let page = app.page("validation", None).unwrap();
    assert!(page
        .kpis
        .iter()
        .any(|kpi| kpi.label == "Completed" && kpi.value == "1"));

    // What is wrong is refused, and changes nothing.
    assert!(run_rejected(
        &mut app,
        &format!("set-validation-stage {test} release completed")
    )
    .contains("already completed"));
    assert!(run_rejected(
        &mut app,
        &format!("set-validation-stage {test} beta completed")
    )
    .contains("the stage must be one of"));
    assert!(run_rejected(
        &mut app,
        &format!("set-validation-stage {test} release done")
    )
    .contains("the state must be one of"));
    assert!(
        run_rejected(&mut app, "set-validation-stage q-0001 release completed")
            .contains("not a validation test")
    );
    assert!(
        run_rejected(&mut app, r#"add-validation-test "thermal cycling""#)
            .contains("already a validation test")
    );
    assert!(run_rejected(
        &mut app,
        r#"add-validation-test "Vibration" --linked=q-9999"#
    )
    .contains("not a failure mode or a failure cause"));
    assert!(run_rejected(
        &mut app,
        r#"add-validation-test "Vibration" --due=tomorrow"#
    )
    .contains("YYYY-MM-DD"));
    assert!(
        run_rejected(&mut app, r#"add-validation-test "Vibration" --kind=magic"#)
            .contains("--kind must be one of")
    );
}

#[test]
fn a_project_is_brought_in_from_files_and_the_ai_pilot_proposes_the_next_steps() {
    use crate::journal::Journal;
    let directory = std::env::temp_dir().join(format!("open-eqms-import-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let write = |name: &str, text: &str| {
        let path = directory.join(name);
        std::fs::write(&path, text).unwrap();
        path.display().to_string()
    };
    let scope = write(
        "scope.md",
        "# Scope\nCooling line for hardened parts.\nOut of scope: packaging.",
    );
    let requirements = write(
        "requirements.csv",
        "Requirement;Priority;Source\nPart hardness >= 55 HRC;must;Customer drawing\n\"Cycle time <= 30 s, per part\";should;\nPart hardness >= 55 HRC;must;again\n",
    );
    let list = write("list.txt", "- Water below 30 C\n2. Operator is trained\n\n");
    let orders = write(
        "orders.csv",
        "Order,Product,Quantity,Due,Customer\nHub batch 1,Hub,500,2027-01-15,ACME\nHub batch 2,Hub,0,2027-02-15,ACME\n",
    );

    let mut app = DemoApp::new();
    let journal = Journal::at(directory.join("state.journal"));
    let run = |app: &mut DemoApp, line: &str| {
        let args = cli::split_command_line(line).unwrap();
        session::run_recorded(app, &journal, &args)
    };
    for line in QUALITY_SCENARIO.lines() {
        assert_eq!(run(&mut app, line).output.exit_code, 0, "{line}");
    }
    // Nothing is brought in yet: the pilot asks for the scope, the statement, the requirements.
    let said = app.ai_brief().unwrap();
    assert!(said.contains("import-project scope") && said.contains("import-project statement"));
    assert!(said.contains("import-project requirements") && said.contains("COMMANDS"));

    let recorded = run(&mut app, &format!("import-project scope {scope}"));
    assert_eq!(recorded.output.exit_code, 0, "{}", recorded.output.stderr);
    assert!(
        recorded.output.stdout.contains("1 of 1 entries"),
        "{}",
        recorded.output.stdout
    );
    let recorded = run(
        &mut app,
        &format!("import-project requirements {requirements}"),
    );
    assert!(
        recorded.output.stdout.contains("2 of 3 entries"),
        "{}",
        recorded.output.stdout
    );
    assert!(recorded.output.stdout.contains("already requirement"));
    let recorded = run(&mut app, &format!("import-project requirements {list}"));
    assert!(recorded.output.stdout.contains("2 of 2 entries"));
    let recorded = run(&mut app, &format!("import-project orders {orders}"));
    assert!(
        recorded.output.stdout.contains("1 of 2 entries"),
        "{}",
        recorded.output.stdout
    );
    // What is wrong with the file is refused as a whole.
    assert_ne!(
        run(&mut app, "import-project orders nothing.csv")
            .output
            .exit_code,
        0
    );
    assert_ne!(
        run(&mut app, &format!("import-project plans {scope}"))
            .output
            .exit_code,
        0
    );
    assert_ne!(run(&mut app, "import-project orders").output.exit_code, 0);

    let page = app.page("requirements", None).unwrap();
    assert!(page
        .kpis
        .iter()
        .any(|kpi| kpi.label == "Requirements" && kpi.value == "4"));
    assert!(page
        .kpis
        .iter()
        .any(|kpi| kpi.label == "Must, open" && kpi.value == "1"));
    assert_eq!(page.tables[1].rows.len(), 1);
    // Cover one: it moves from open to covered and the pilot stops asking for it.
    let requirement = page.tables[0].rows[0].id.clone();
    let form = app
        .easy_form(Some(&requirement), "Cover requirement", false)
        .unwrap();
    assert_eq!(form.verb, "cover-requirement");
    assert!(app.easy_form(None, "Cover requirement", false).is_err());
    let before = app.proposals().unwrap().len();
    let covered = run(&mut app, &format!("cover-requirement {requirement} q-0012"));
    assert!(
        covered.output.stdout.contains("is covered by"),
        "{}",
        covered.output.stdout
    );
    assert_eq!(app.proposals().unwrap().len(), before - 1);
    let twice = run(&mut app, &format!("cover-requirement {requirement} q-0012"));
    assert_ne!(twice.output.exit_code, 0);
    assert!(format!("{}{}", twice.output.stdout, twice.output.stderr).contains("already covered"));
    let pilot = app.page("aipilot", Some("1")).unwrap();
    assert!(pilot.detail.is_some() && !pilot.tables[0].rows.is_empty());
    assert!(app.page("aipilot", Some("999")).is_err());

    // Replaying the journal rebuilds the same project, with no file at all.
    for path in [&scope, &requirements, &list, &orders] {
        std::fs::remove_file(path).unwrap();
    }
    let mut again = DemoApp::new();
    session::replay_journal(&mut again, &journal).unwrap();
    assert_eq!(
        again.page("requirements", None).unwrap().kpis,
        app.page("requirements", None).unwrap().kpis
    );
    std::fs::remove_dir_all(&directory).ok();
}

#[test]
fn the_ai_may_lead_only_after_the_person_switches_it_on() {
    let mut app = DemoApp::new();
    assert!(!app.ai_lead());
    assert!(run_ok(&mut app, "ai-lead").contains("off"));
    assert!(
        !cli::is_mutating("ai-lead"),
        "a setting of the session, not a fact of the project"
    );
    assert!(run_ok(&mut app, "ai-lead on").contains("on"));
    assert!(app.ai_lead());
    run_ok(&mut app, "ai-lead off");
    assert!(!app.ai_lead());
    let wrong = cli::run_command(&mut app, &cli::split_command_line("ai-lead maybe").unwrap());
    assert_eq!(wrong.exit_code, cli::USAGE_EXIT_CODE);
    assert!(wrong.stderr.contains("ai-lead [on|off|status]"));
}

#[test]
fn a_ppap_part_gets_submissions_with_the_eighteen_elements_as_the_level_asks() {
    let mut app = DemoApp::new();
    let page = app.page("ppap", None).unwrap();
    assert!(page
        .kpis
        .iter()
        .any(|kpi| kpi.label == "Parts" && kpi.value == "0"));
    assert_eq!(
        app.easy_form(None, "New PPAP part", false).unwrap().verb,
        "add-ppap-part"
    );
    assert!(app.easy_form(None, "New submission", false).is_err());

    let said = run_ok(
        &mut app,
        r#"add-ppap-part HUB-100 --name="Wheel hub" --customer=ACME --supplier=Supplier-A --supplier-code=K1"#,
    );
    assert!(said.contains("HUB-100"), "{said}");
    let part = app.page("ppap", None).unwrap().tables[1].rows[0].id.clone();
    assert!(run_rejected(
        &mut app,
        r#"add-ppap-part hub-100 --name="Other" --customer=acme"#
    )
    .contains("already exists"));
    // The same number for another customer is another part.
    run_ok(
        &mut app,
        r#"add-ppap-part HUB-100 --name="Wheel hub" --customer=Other"#,
    );
    assert!(run_rejected(&mut app, "add-ppap-part X-1").contains("--name is required"));

    assert_eq!(
        app.easy_form(Some(&part), "New submission", false)
            .unwrap()
            .verb,
        "add-ppap-submission"
    );
    let said = run_ok(
        &mut app,
        &format!(
            "add-ppap-submission {part} --level=3 --revision=B --reason=\"Engineering change(s)\""
        ),
    );
    assert!(said.contains("with 18 elements"), "{said}");
    let page = app.page("ppap", None).unwrap();
    let submission = page.tables[0].rows[0].id.clone();
    assert!(page
        .kpis
        .iter()
        .any(|kpi| kpi.label == "Submissions" && kpi.value == "1"));
    // Level 3 asks for the design record and the warrant to be submitted; the master sample is kept.
    let elements = &page.tables[2];
    assert_eq!(elements.rows.len(), 18);
    let text = format!("{:?}", elements.rows);
    assert!(text.contains("Design Records") && text.contains("Part Submission Warrant"));
    assert!(page
        .kpis
        .iter()
        .any(|kpi| kpi.label == "Documents missing" && kpi.value != "0"));
    assert!(page
        .findings
        .iter()
        .any(|finding| finding.title.contains("still lacks")));

    // A document answers an element; the master sample is only retained at level 3.
    // Element 3 (the customer's approval) has no record to be made from; the design record
    // and the others are made by make-ppap and so are not missing.
    let design = elements.rows[2].id.clone();
    let before = page
        .kpis
        .iter()
        .find(|kpi| kpi.label == "Documents missing")
        .unwrap()
        .value
        .parse::<u32>()
        .unwrap();
    run_ok(
        &mut app,
        &format!("set-ppap-element {design} --file=drawing-rev-B.pdf --notes=\"released\""),
    );
    let page = app.page("ppap", Some(&design)).unwrap();
    let after = page
        .kpis
        .iter()
        .find(|kpi| kpi.label == "Documents missing")
        .unwrap()
        .value
        .parse::<u32>()
        .unwrap();
    assert_eq!(after, before - 1);
    assert!(page.detail.as_ref().unwrap().title.contains(&design));
    assert!(format!("{:?}", page.detail).contains("drawing-rev-B.pdf"));
    run_ok(
        &mut app,
        &format!("set-ppap-element {design} --status=retain --include=no"),
    );
    assert_eq!(
        app.easy_form(Some(&design), "Set element", false)
            .unwrap()
            .verb,
        "set-ppap-element"
    );
    assert!(app
        .easy_form(Some(&submission), "Set element", false)
        .is_err());

    // The result of the submission.
    run_ok(&mut app, &format!("set-ppap-result {submission} interim"));
    assert!(app
        .page("ppap", Some(&submission))
        .unwrap()
        .kpis
        .iter()
        .any(|kpi| kpi.label == "Not approved" && kpi.value == "1"));
    assert!(
        run_rejected(&mut app, &format!("set-ppap-result {submission} interim"))
            .contains("already")
    );
    assert_eq!(
        app.easy_form(Some(&submission), "Submission result", false)
            .unwrap()
            .verb,
        "set-ppap-result"
    );

    // Wrong input is refused and changes nothing.
    assert!(run_rejected(
        &mut app,
        &format!("add-ppap-submission {part} --level=3 --revision=b")
    )
    .contains("already has a level 3"));
    assert!(
        run_rejected(&mut app, &format!("add-ppap-submission {part} --level=7"))
            .contains("--level must be one of")
    );
    assert!(run_rejected(
        &mut app,
        &format!("add-ppap-submission {part} --reason=whim")
    )
    .contains("--reason must be one of"));
    assert!(run_rejected(&mut app, "add-ppap-submission q-9999").contains("not a PPAP part"));
    assert!(run_rejected(&mut app, &format!("set-ppap-element {design}")).contains("at least one"));
    assert!(run_rejected(
        &mut app,
        &format!("set-ppap-element {design} --status=maybe")
    )
    .contains("--status must be one of"));
    assert!(
        run_rejected(&mut app, &format!("set-ppap-result {submission} done"))
            .contains("the result must be one of")
    );
    assert!(app.page("ppap", Some("q-9999")).is_err());
}

#[test]
fn the_state_is_exported_as_the_json_of_the_open_eqms_container() {
    let mut app = DemoApp::new();
    for line in QUALITY_SCENARIO.lines() {
        run_ok(&mut app, line);
    }
    run_ok(
        &mut app,
        r#"add-ppap-part HUB-1 --name="Hub \ A" --customer=ACME"#,
    );
    let (json, count) = app.export_container().unwrap();
    assert!(count > 10);
    assert!(json.starts_with("{\n  \"format\": \"open-eqms-container\""));
    assert!(
        json.contains("\"type\": \"ppap.part\"") && json.contains("\"type\": \"quality.subject\"")
    );
    // Text is escaped, references are relations, nothing depends on the clock.
    assert!(json.contains(r#"Hub \\ A"#), "{json}");
    assert!(
        json.contains("{\"type\": \"characteristic\", \"to\": \"q-0007\"}"),
        "{json}"
    );
    assert_eq!(json, app.export_container().unwrap().0, "deterministic");
    let json = app
        .sending_to("owner", |app| app.export_container())
        .unwrap()
        .0;

    let path = std::env::temp_dir().join(format!("open-eqms-export-{}.json", std::process::id()));
    let said = run_ok(&mut app, &format!("export-container {}", path.display()));
    assert!(said.contains(&format!("{count} objects")), "{said}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), json);
    std::fs::remove_file(&path).unwrap();
    assert!(!cli::is_mutating("export-container"));
}

#[test]
fn drawings_start_a_product_bom_and_operations_draw_their_process_bom_from_it() {
    let mut app = DemoApp::new();
    for page in ["drawings", "designbom", "productionbom"] {
        assert!(
            app.page(page, None)
                .unwrap()
                .findings
                .iter()
                .any(|f| f.title.starts_with("no ")),
            "{page}"
        );
    }
    assert_eq!(
        app.easy_form(None, "New drawing", false).unwrap().verb,
        "add-drawing"
    );
    assert!(app.easy_form(None, "Drawing status", false).is_err());

    // A drawing with the option starts the product BOM of its product.
    let said = run_ok(
        &mut app,
        r#"add-drawing HUB-100 --title="Wheel hub assembly" --product=Hub --kind=assembly --file=hub-100.pdf --bom=yes"#,
    );
    assert!(said.contains("started the product BOM of Hub"), "{said}");
    assert!(
        run_rejected(&mut app, r#"add-drawing HUB-100 --title=x --product=Hub"#)
            .contains("already exists")
    );
    assert!(run_rejected(
        &mut app,
        r#"add-drawing HUB-200 --title=x --product=Hub --bom=yes"#
    )
    .contains("already has a product BOM"));
    assert!(
        run_rejected(&mut app, "add-drawing HUB-300 --product=Hub").contains("--title is required")
    );
    assert!(run_rejected(
        &mut app,
        "add-drawing HUB-300 --title=x --product=Hub --kind=sketch"
    )
    .contains("--kind must be one of"));
    let drawing = app.page("drawings", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    let root = app.page("designbom", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    assert!(app
        .easy_form(Some(&drawing), "Drawing status", false)
        .is_ok());
    assert!(app.easy_form(None, "New BOM item", false).is_ok());

    // Release it; an obsolete drawing cannot be released again.
    run_ok(&mut app, &format!("set-drawing-status {drawing} released"));
    assert!(app
        .page("drawings", None)
        .unwrap()
        .kpis
        .iter()
        .any(|k| k.label == "Released" && k.value == "1"));
    assert!(
        run_rejected(&mut app, &format!("set-drawing-status {drawing} released"))
            .contains("already")
    );
    assert!(run_rejected(&mut app, "set-drawing-status q-9999 released").contains("not a drawing"));

    // Items go under the product; the tree gives each a level.
    run_ok(&mut app, &format!("add-bom-item Hub --part=HUB-101 --description=\"Hub body\" --quantity=1 --parent={root} --drawing={drawing}"));
    run_ok(&mut app, &format!("add-bom-item Hub --part=BOLT-8 --description=\"Wheel bolt\" --quantity=5 --parent={root}"));
    let body = app.page("designbom", None).unwrap().tables[0].rows[1]
        .id
        .clone();
    run_ok(&mut app, &format!("add-bom-item Hub --part=BUSH-1 --description=Bush --quantity=2 --unit=pcs --parent={body}"));
    let page = app.page("designbom", None).unwrap();
    let text = format!("{:?}", page.tables[0].rows);
    assert!(
        text.contains("\"1.1\"") && text.contains("\"1.2\"") && text.contains("\"1.1.1\""),
        "{text}"
    );
    assert!(page
        .findings
        .iter()
        .any(|f| f.title == "items with no drawing"));
    assert!(run_rejected(
        &mut app,
        "add-bom-item Hub --part=X --description=x --quantity=1"
    )
    .contains("already has its top item"));
    assert!(run_rejected(
        &mut app,
        &format!("add-bom-item Hub --part=BOLT-8 --description=x --quantity=1 --parent={root}")
    )
    .contains("already in that place"));
    assert!(run_rejected(
        &mut app,
        &format!("add-bom-item Gear --part=X --description=x --quantity=1 --parent={root}")
    )
    .contains("belongs to Hub"));
    assert!(run_rejected(
        &mut app,
        &format!("add-bom-item Hub --part=Y --description=x --quantity=0 --parent={root}")
    )
    .contains("above 0"));
    assert!(run_rejected(&mut app, &format!("add-bom-item Hub --part=Y --description=x --quantity=1 --parent={root} --drawing=q-9999")).contains("not a drawing"));

    // The Process BOM is drawn from the product BOM: the parts that are not assemblies.
    assert!(app
        .page("productionbom", None)
        .unwrap()
        .findings
        .iter()
        .any(|f| f.title.contains("no Process BOM")));
    let said = run_ok(
        &mut app,
        "derive-process-bom Hub --operation=\"Assembly 10\"",
    );
    assert!(said.contains("2 items"), "{said}");
    let page = app.page("productionbom", None).unwrap();
    assert_eq!(page.tables[0].rows.len(), 2);
    assert!(page
        .kpis
        .iter()
        .any(|k| k.label == "From the product BOM" && k.value == "2"));
    assert!(page
        .findings
        .iter()
        .all(|f| !f.title.contains("no operation uses")));
    assert!(run_rejected(
        &mut app,
        "derive-process-bom Hub --operation=\"Assembly 10\""
    )
    .contains("already in the Process BOM"));
    assert!(
        run_rejected(&mut app, "derive-process-bom Gear --operation=x").contains("no product BOM")
    );
    // A part of the design added later is told as not used; one the operations add themselves is marked.
    run_ok(
        &mut app,
        &format!("add-bom-item Hub --part=CAP-1 --description=Cap --quantity=1 --parent={root}"),
    );
    assert!(app
        .page("productionbom", None)
        .unwrap()
        .findings
        .iter()
        .any(|f| f.title.contains("no operation uses")));
    run_ok(
        &mut app,
        "add-process-bom-item Hub --operation=Packing --item=Carton --quantity=1",
    );
    run_ok(
        &mut app,
        &format!("add-process-bom-item Hub --operation=Pressing --from={body} --quantity=2"),
    );
    let page = app.page("productionbom", None).unwrap();
    assert!(page
        .kpis
        .iter()
        .any(|k| k.label == "Not from the design" && k.value == "1"));
    assert!(page
        .findings
        .iter()
        .any(|f| f.title.contains("quantities that differ")));
    assert!(run_rejected(
        &mut app,
        "add-process-bom-item Hub --operation=Packing --item=carton --quantity=1"
    )
    .contains("already used"));
    assert!(
        run_rejected(&mut app, "add-process-bom-item Hub --item=x --quantity=1")
            .contains("--operation is required")
    );
    assert!(run_rejected(
        &mut app,
        &format!("add-process-bom-item Gear --operation=a --from={body}")
    )
    .contains("belongs to Hub"));
    assert_eq!(
        app.easy_form(None, "Derive Process BOM", false)
            .unwrap()
            .verb,
        "derive-process-bom"
    );
    assert_eq!(
        app.easy_form(None, "New Process BOM item", false)
            .unwrap()
            .verb,
        "add-process-bom-item"
    );
    assert!(app.page("designbom", Some("q-9999")).is_err());

    // An obsolete drawing is told on the BOM that still uses it.
    run_ok(&mut app, &format!("set-drawing-status {drawing} obsolete"));
    assert!(app
        .page("designbom", None)
        .unwrap()
        .findings
        .iter()
        .any(|f| f.title.contains("drawing is obsolete")));
    assert!(
        run_rejected(&mut app, &format!("set-drawing-status {drawing} released"))
            .contains("obsolete")
    );
}

#[test]
fn functions_and_poka_yoke_are_kept_against_the_failure_modes() {
    let mut app = DemoApp::new();
    for line in QUALITY_SCENARIO.lines() {
        run_ok(&mut app, line);
    }
    assert!(app
        .page("functions", None)
        .unwrap()
        .findings
        .iter()
        .any(|f| f.title.starts_with("no function")));
    run_ok(
        &mut app,
        r#"add-function "Cool the hub to 30 C" --element="Quench step""#,
    );
    assert!(
        run_rejected(&mut app, r#"add-function "cool the hub to 30 c""#)
            .contains("already function")
    );
    let id = app.page("functions", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    run_ok(&mut app, &format!("set-function-status {id} retired"));
    assert!(app
        .page("functions", None)
        .unwrap()
        .kpis
        .iter()
        .any(|k| k.label == "Retired" && k.value == "1"));
    assert!(
        run_rejected(&mut app, &format!("set-function-status {id} retired")).contains("already")
    );
    assert!(
        run_rejected(&mut app, &format!("set-function-status {id} gone"))
            .contains("the status must be one of")
    );
    assert!(run_rejected(&mut app, "set-function-status q-9999 retired").contains("not a function"));
    assert_eq!(
        app.easy_form(None, "New function", false).unwrap().verb,
        "add-function"
    );
    assert_eq!(
        app.easy_form(Some(&id), "Function status", false)
            .unwrap()
            .verb,
        "set-function-status"
    );

    // A severe failure mode, with and without a poka-yoke.
    run_ok(
        &mut app,
        r#"add-catalog-failure ehs "Coolant leak" --effect="Spill" --severity=9"#,
    );
    let pattern = app.page("failurecatalog", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    run_ok(&mut app, &format!("use-catalog-failure {pattern} q-0012"));
    let mode = app.page("failuremodes", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    assert!(app
        .page("pokayoke", None)
        .unwrap()
        .findings
        .iter()
        .any(|f| f.title.contains("no poka-yoke")));
    assert_eq!(
        app.easy_form(Some(&mode), "New poka-yoke", false)
            .unwrap()
            .verb,
        "add-poka-yoke"
    );
    assert!(app.easy_form(None, "Poka-yoke status", false).is_err());
    let said = run_ok(
        &mut app,
        &format!(
            r#"add-poka-yoke {mode} "Level sensor" --kind=prevention_and_detection --mechanism="Float switch" --reaction="Stop the pump" --target=95"#
        ),
    );
    assert!(said.contains("Level sensor"), "{said}");
    let page = app.page("pokayoke", None).unwrap();
    assert!(page.findings.iter().all(|f| !f.title.contains("severe")));
    assert!(page
        .kpis
        .iter()
        .any(|k| k.label == "Proposed or planned" && k.value == "1"));
    let py = page.tables[0].rows[0].id.clone();
    run_ok(&mut app, &format!("set-poka-yoke-status {py} implemented"));
    assert!(app
        .page("pokayoke", Some(&py))
        .unwrap()
        .findings
        .iter()
        .any(|f| f.title.contains("not verified")));
    run_ok(&mut app, &format!("set-poka-yoke-status {py} verified"));
    assert!(app
        .page("pokayoke", None)
        .unwrap()
        .kpis
        .iter()
        .any(|k| k.label == "Verified" && k.value == "1"));
    assert_eq!(
        app.easy_form(Some(&py), "Poka-yoke status", false)
            .unwrap()
            .verb,
        "set-poka-yoke-status"
    );

    assert!(run_rejected(
        &mut app,
        &format!(r#"add-poka-yoke {mode} "level sensor" --mechanism=a --reaction=b"#)
    )
    .contains("already a poka-yoke"));
    assert!(run_rejected(
        &mut app,
        r#"add-poka-yoke q-9999 X --mechanism=a --reaction=b"#
    )
    .contains("not a failure mode"));
    assert!(
        run_rejected(&mut app, &format!(r#"add-poka-yoke {mode} X --reaction=b"#))
            .contains("--mechanism is required")
    );
    assert!(run_rejected(
        &mut app,
        &format!(r#"add-poka-yoke {mode} X --mechanism=a --reaction=b --kind=magic"#)
    )
    .contains("--kind must be one of"));
    assert!(run_rejected(
        &mut app,
        &format!(r#"add-poka-yoke {mode} X --mechanism=a --reaction=b --target=150"#)
    )
    .contains("0 to 100"));
    assert!(run_rejected(
        &mut app,
        &format!(r#"add-poka-yoke {mode} X --mechanism=a --reaction=b --cause=q-9999"#)
    )
    .contains("not a failure cause"));
    assert!(app.page("pokayoke", Some("q-9999")).is_err());
}

#[test]
fn a_shared_container_is_taken_in_with_its_references_and_the_journal_replays_it() {
    let directory =
        std::env::temp_dir().join(format!("open-eqms-container-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let mut source = DemoApp::new();
    for line in QUALITY_SCENARIO.lines() {
        run_ok(&mut source, line);
    }
    run_ok(
        &mut source,
        r#"add-ppap-part HUB-1 --name="Hub \ A" --customer=ACME"#,
    );
    run_ok(
        &mut source,
        "add-drawing D-100 --title=Hub --product=Hub --revision=A --bom=yes",
    );
    let (json, count) = source.export_container().unwrap();
    let file = directory.join("shared.json");
    std::fs::write(&file, &json).unwrap();

    let journal = crate::journal::Journal::at(directory.join("state.journal"));
    let mut app = DemoApp::new();
    let args = cli::split_command_line(&format!("import-container {}", file.display())).unwrap();
    let recorded = session::run_recorded(&mut app, &journal, &args);
    assert_eq!(recorded.output.exit_code, 0, "{}", recorded.output.stdout);
    assert!(
        recorded
            .output
            .stdout
            .contains(&format!("{count} of {count} objects taken in")),
        "{}",
        recorded.output.stdout
    );
    // The same objects (new identities), with their references following them.
    let (again, again_count) = app.export_container().unwrap();
    assert_eq!(again_count, count);
    let types = |text: &str| {
        let mut found = text
            .lines()
            .filter_map(|line| line.split("\"type\": \"").nth(1))
            .map(|rest| rest.split('"').next().unwrap().to_owned())
            .collect::<Vec<_>>();
        found.sort();
        found
    };
    assert_eq!(types(&json), types(&again));
    assert_eq!(
        json.matches("\"to\": ").count(),
        again.matches("\"to\": ").count()
    );
    assert!(again.contains(r#"Hub \\ A"#));
    // Taken in again, nothing is doubled.
    let second = session::run_recorded(&mut app, &journal, &args);
    assert_eq!(second.output.exit_code, 0);
    assert_eq!(app.export_container().unwrap().1, count);
    // The journal alone brings the same state back.
    let mut replayed = DemoApp::new();
    session::replay_journal(&mut replayed, &journal).unwrap();
    assert_eq!(replayed.export_container().unwrap().0, again);
    // Refusals.
    let bad = cli::split_command_line("import-container nothing.json").unwrap();
    assert_eq!(
        session::run_recorded(&mut app, &journal, &bad)
            .output
            .exit_code,
        cli::USAGE_EXIT_CODE
    );
    assert!(run_rejected(&mut app, "import-object no.such.type q-1").contains("not an object type"));
    assert!(cli::is_mutating("import-object") && !cli::is_mutating("import-container"));
    std::fs::remove_dir_all(&directory).ok();
}

#[test]
fn the_fmea_registers_hold_design_elements_interfaces_gaps_lessons_reviews_and_the_team() {
    let mut app = DemoApp::new();
    for slug in [
        "design-element",
        "interface",
        "p-diagram",
        "software-characteristic",
        "requirement-gap",
        "learning-case",
        "review",
        "team-member",
    ] {
        let register = crate::registers_model::register_of_slug(slug).unwrap();
        let page = app.page(register.page, None).unwrap();
        assert!(
            page.findings.iter().any(|f| f.title.starts_with("no ")),
            "{slug}"
        );
        assert_eq!(page.actions[0].command, format!("add-record {slug}"));
        // The button of the page opens the form of the same command.
        assert_eq!(
            crate::actions::action_click(&page.actions[0].command),
            crate::actions::ActionClick::Form(register.new_label)
        );
    }
    // A form needs the records it points to.
    assert!(app
        .easy_form(None, "New interface", false)
        .unwrap_err()
        .contains("no design element yet"));

    let housing = run_ok(
        &mut app,
        "add-record design-element Housing --kind=assembly",
    );
    assert!(housing.contains("quality.design_element q-"), "{housing}");
    let housing = housing
        .split_whitespace()
        .nth(2)
        .unwrap()
        .trim_end_matches(':')
        .to_owned();
    let led = run_ok(&mut app, "add-record design-element \"LED module\"");
    let led = led
        .split_whitespace()
        .nth(2)
        .unwrap()
        .trim_end_matches(':')
        .to_owned();
    assert!(run_rejected(&mut app, "add-record design-element housing").contains("already"));
    assert!(
        run_rejected(&mut app, "add-record design-element X --kind=cloud")
            .contains("--kind must be one of")
    );
    assert!(run_rejected(&mut app, "add-record nothing X").contains("not a register"));
    assert!(
        run_rejected(&mut app, "add-record design-element X --colour=red")
            .contains("unknown option")
    );

    let form = app.easy_form(None, "New interface", false).unwrap();
    assert_eq!(form.verb, "add-record");
    run_ok(
        &mut app,
        &format!("add-record interface \"Snap fit\" --from={housing} --to={led} --kind=physical"),
    );
    assert!(run_rejected(
        &mut app,
        &format!("add-record interface X --from={housing} --to=q-9999")
    )
    .contains("is not a design element"));
    assert!(run_rejected(
        &mut app,
        &format!("add-record interface X --from={housing}")
    )
    .contains("--to is required"));
    let page = app.page("interfaces", None).unwrap();
    assert!(page.tables[0].rows[0]
        .cells
        .iter()
        .any(|cell| format!("{cell:?}").contains("Housing")));

    run_ok(
        &mut app,
        "add-record software-characteristic \"Responsive layout\" --category=usability --requirement=\"Widgets adapt to the window\" --criticality=high",
    );
    let characteristic = rows_of_type(&app, "quality.software_characteristic");
    run_ok(
        &mut app,
        &format!("set-record-status {characteristic} active"),
    );
    assert!(app
        .page("softwarechars", None)
        .unwrap()
        .findings
        .iter()
        .any(|f| f.title.contains("no way of verifying")));
    assert!(run_rejected(
        &mut app,
        &format!("set-record-status {characteristic} active")
    )
    .contains("already"));
    assert!(run_rejected(
        &mut app,
        &format!("set-record-status {characteristic} dead")
    )
    .contains("status must be one of"));
    let interface = rows_of_type(&app, "quality.interface");
    assert!(
        run_rejected(&mut app, &format!("set-record-status {interface} retired"))
            .contains("has a status")
    );
    assert!(run_rejected(&mut app, "set-record-status q-9999 retired").contains("not a record"));

    run_ok(
        &mut app,
        &format!(
            "add-record requirement-gap \"Narrow widths undefined\" --severity=9 --area=GUI --linked_characteristic={characteristic}"
        ),
    );
    assert!(
        run_rejected(&mut app, "add-record requirement-gap X --severity=11")
            .contains("from 1 to 10")
    );
    assert!(app
        .page("requirementgaps", None)
        .unwrap()
        .findings
        .iter()
        .any(|f| f.title.contains("severe requirement gaps")));
    run_ok(
        &mut app,
        "add-record learning-case \"Blank GUI after schema change\" --cause=\"Old snapshot overwrote new data\" --lessons=\"Migrate before render\"",
    );
    run_ok(
        &mut app,
        "add-record p-diagram Housing --noise_factors=Heat",
    );
    assert!(run_rejected(
        &mut app,
        "add-record review \"FMEA review\" --due=2027-13-40"
    )
    .contains("YYYY-MM-DD"));
    run_ok(
        &mut app,
        "add-record review \"FMEA review\" --due=2027-02-01 --kind=fmea_review",
    );
    assert!(app
        .page("reviewschedules", None)
        .unwrap()
        .findings
        .iter()
        .any(|f| f.items.iter().any(|item| item.starts_with("2027-02-01"))));
    run_ok(
        &mut app,
        "add-record team-member Ana --role=\"Quality engineer\"",
    );
    for page in [
        "designelements",
        "interfaces",
        "pdiagrams",
        "softwarechars",
        "requirementgaps",
        "learningcases",
        "reviewschedules",
        "fmeateam",
    ] {
        let built = app.page(page, None).unwrap();
        assert!(
            built.findings.iter().all(|f| !f.title.starts_with("no ")),
            "{page}"
        );
        assert!(!built.tables[0].rows.is_empty(), "{page}");
    }

    // The registers travel in the shared container and come back from it.
    let (json, count) = app.export_container().unwrap();
    assert!(json.contains("\"type\": \"quality.interface\"") && json.contains("\"from\""));
    let directory =
        std::env::temp_dir().join(format!("open-eqms-registers-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let file = directory.join("registers.json");
    std::fs::write(&file, &json).unwrap();
    let journal = crate::journal::Journal::at(directory.join("state.journal"));
    let mut other = DemoApp::new();
    let args = cli::split_command_line(&format!("import-container {}", file.display())).unwrap();
    let recorded = session::run_recorded(&mut other, &journal, &args);
    assert_eq!(recorded.output.exit_code, 0, "{}", recorded.output.stdout);
    assert_eq!(other.export_container().unwrap().1, count);
    std::fs::remove_dir_all(&directory).ok();
}

/// The identity of the first object of a type (for a test).
fn rows_of_type(app: &DemoApp, type_name: &str) -> String {
    let (json, _) = app.export_container().unwrap();
    let marker = format!("\"type\": \"{type_name}\"");
    let line = json.lines().find(|line| line.contains(&marker)).unwrap();
    line.split("\"id\": \"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .to_owned()
}

#[test]
fn the_files_of_open_fmea_and_open_ppap_are_taken_in_once_and_the_journal_replays_them() {
    let directory = std::env::temp_dir().join(format!("open-eqms-foreign-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let fmea = directory.join("open_fmea.container");
    std::fs::write(
        &fmea,
        r#"{"projects": [{"id": "P1", "name": "Headlamp", "types": ["DFMEA", "PFMEA"], "owner": "Ana", "start": "2025-01-15", "status": "In Progress", "revision": "A"}],
 "team": [{"id": "U1", "name": "Ana Novak", "role": "FMEA Lead", "department": "Quality"}],
 "dfmea": [{"id": "DF-001", "element": "Housing", "function": "Seal the lamp", "failure": "Lens crack", "effect": "Water ingress", "cause": "Impact", "s": 8, "o": 4, "d": 4, "status": "In Progress", "failureModeId": "FM-001", "causeIds": ["C-0007"]},
           {"id": "DF-002", "element": "Housing", "function": "Seal the lamp", "failure": "Bad row", "effect": "x", "cause": "y", "s": 11, "o": 4, "d": 4}],
 "pfmea": [{"id": "PF-001", "step": "10 - Welding", "function": "Join parts", "failure": "Poor weld", "effect": "Leak", "cause": "Drift", "s": 9, "o": 4, "d": 4, "status": "Closed"}],
 "actions": [{"id": "A-1", "title": "Add a bracket", "linked": "FM-001", "type": "Design Action", "responsible": "Marko", "due": "30.04.2025", "status": "In Progress"},
             {"id": "A-2", "title": "Lost", "linked": "FM-404", "type": "Process Action", "responsible": "x", "due": "30.04.2025"}],
 "validations": [{"id": "V1", "name": "Optical test", "linked": "DF-001, PF-001", "stages": [1, 1, 2, 0, 0, 3], "status": "In Execution"}],
 "pokaYoke": [{"id": "PY-1", "name": "Presence sensor", "type": "Prevention + Detection", "linkedFailure": "DF-001", "mechanism": "Sensor", "reaction": "Block", "status": "Planned", "effectivenessTarget": 90}],
 "functions": [{"id": "FN-1", "name": "Seal the lamp"}],
 "designElements": [{"id": "EL-1", "name": "Housing", "status": "Active"}, {"id": "EL-2", "name": "LED module", "status": "Active"}],
 "interfaces": [{"id": "I-1", "name": "Snap fit", "fromId": "EL-1", "toId": "EL-2", "type": "Physical"}],
 "softwareCharacteristics": [{"id": "SWC-1", "name": "Responsive layout", "category": "Usability", "requirement": "Adapts", "criticality": "High", "status": "Active"}],
 "requirementGaps": [{"id": "G-1", "text": "Narrow widths undefined", "severity": 7, "status": "Converted to software characteristic", "linkedCharacteristic": "SWC-1"}],
 "learningCases": [{"id": "CASE-1", "title": "Blank GUI", "methods": ["5WHY", "Change Impact"], "lessons": ["Migrate first", "Keep recovery"]}],
 "preventionControls": [{"id": "PC-1", "name": "Locator pins", "linked": "FM-001"}, {"id": "PC-2", "name": "Lost control", "linked": "FM-404"}],
 "detectionControls": [{"id": "DC-1", "name": "Leak test", "method": "Pressure test", "type": "Automated", "linked": "DF-001"}],
 "processControls": [{"id": "PCC-1", "step": "10 - Weld check", "name": "Weld presence", "type": "Measurement", "method": "Camera", "frequency": "Each piece"}],
 "evidence": [{"id": "E1", "name": "Bracket test", "link": "X / A-1", "type": "Validation", "method": "Lab test", "date": "08 May 2025"}, {"id": "E2", "name": "Dangling", "link": "F-01", "date": "08 May 2025"}],
 "eightD": [{"id": "8D-1", "title": "Water ingress", "linkedFailure": "DF-001", "status": "In Progress", "owner": "Ana", "team": "Quality", "steps": {"D0": "Stock blocked.", "D3": "Contain."}}],
 "rootCauseAnalyses": [{"id": "RCA-1", "linkedFailure": "DF-001", "whyChain": ["Why? Seal loose."], "categories": {"Man": ["Operator varies"], "Machine": []}}, {"id": "RCA-2", "linkedFailure": "NOPE"}]}"#,
    )
    .unwrap();
    let ppap = directory.join("open_ppap_backup.json");
    std::fs::write(
        &ppap,
        r#"{"app": "open_ppap", "version": 1, "state": {"seq": 2, "parts": [{"id": "part-1", "part_number": "HUB-1", "part_name": "Hub", "customer": "ACME", "supplier_name": "Us", "supplier_code": "S1"}],
 "subs": [{"id": "sub-2", "partId": "part-1", "level": 3, "revision": "B", "reason": "Engineering change(s)", "result": "Rejected", "notes": "",
   "records": {"design_records": {"status": "submit", "include": true, "notes": "see drawing", "data": {}, "files": [{"id": "f1", "name": "hub-100.pdf"}]},
               "dfmea": {"status": "n/a", "include": false, "notes": "", "data": {}, "files": []}}}]}}"#,
    )
    .unwrap();

    let journal = crate::journal::Journal::at(directory.join("state.journal"));
    let mut app = DemoApp::new();
    let run = |app: &mut DemoApp, line: String| {
        let args = cli::split_command_line(&line).unwrap();
        session::run_recorded(app, &journal, &args)
    };
    let recorded = run(&mut app, format!("import-fmea \"{}\"", fmea.display()));
    let said = recorded.output.stdout;
    assert_eq!(recorded.output.exit_code, 0, "{said}");
    assert!(said.contains("S, O and D must be whole numbers"), "{said}");
    assert!(
        said.contains("A-2 (Lost): no line of an analysis carries FM-404"),
        "{said}"
    );
    assert!(
        said.contains("changes") || said.contains("left out"),
        "{said}"
    );
    assert!(
        said.contains("prevention control PC-2") && said.contains("evidence E2"),
        "{said}"
    );
    assert!(said.contains("root cause analysis RCA-2"), "{said}");
    assert!(!said.contains("not taken:"), "{said}");
    // The rows became subjects, failure modes, causes; the status and the action followed.
    let pfmea = format!("{:?}", app.page("pfmea", None).unwrap().tables);
    let dfmea = format!("{:?}", app.page("dfmea", None).unwrap().tables);
    assert!(
        pfmea.contains("Poor weld") && pfmea.contains("closed"),
        "{pfmea}"
    );
    assert!(
        dfmea.contains("Lens crack") && dfmea.contains("in_progress"),
        "{dfmea}"
    );
    assert!(!dfmea.contains("Bad row"));
    let actions = format!("{:?}", app.page("actions", None).unwrap().tables);
    assert!(
        actions.contains("Add a bracket") && !actions.contains("Lost"),
        "{actions}"
    );
    assert!(format!("{:?}", app.page("validation", None).unwrap().tables).contains("Optical test"));
    for page in [
        "pokayoke",
        "functions",
        "designelements",
        "interfaces",
        "softwarechars",
        "requirementgaps",
        "learningcases",
        "fmeateam",
        "fmeaprojects",
    ] {
        let built = app.page(page, None).unwrap();
        assert!(
            built.findings.iter().all(|f| !f.title.starts_with("no ")),
            "{page}"
        );
    }
    assert!(format!("{:?}", app.page("pokayoke", None).unwrap().tables)
        .contains("prevention and detection"));
    assert!(dfmea.contains("Locator pins"), "{dfmea}");
    assert!(app
        .find_by_texts(
            "quality.control",
            &[("technique", "Weld presence (Camera)")]
        )
        .is_some());
    assert!(app
        .find_by_texts("quality.control", &[("technique", "Leak test")])
        .is_some());
    assert!(app
        .find_by_texts(
            "quality.evidence",
            &[
                ("title", "Bracket test"),
                ("result", "inconclusive"),
                ("date", "2025-05-08")
            ]
        )
        .is_some());
    assert!(app
        .find_by_texts("quality.evidence", &[("title", "Dangling")])
        .is_none());
    let report = app
        .find_by_texts("quality.eight_d", &[("title", "Water ingress")])
        .unwrap();
    assert!(app
        .find_by_texts(
            "quality.analysis_entry",
            &[
                ("eight_d", &report),
                ("kind", "why"),
                ("text", "Why? Seal loose.")
            ]
        )
        .is_some());
    assert!(app
        .find_by_texts(
            "quality.analysis_entry",
            &[("eight_d", &report), ("kind", "man")]
        )
        .is_some());
    // Taken in again: nothing more.
    let again = run(&mut app, format!("import-fmea \"{}\"", fmea.display()));
    assert!(
        again.output.stdout.contains("0 commands accepted"),
        "{}",
        again.output.stdout
    );

    let recorded = run(&mut app, format!("import-ppap \"{}\"", ppap.display()));
    assert_eq!(recorded.output.exit_code, 0, "{}", recorded.output.stdout);
    assert!(
        recorded.output.stdout.contains("0 not taken"),
        "{}",
        recorded.output.stdout
    );
    let page = format!("{:?}", app.page("ppap", None).unwrap());
    assert!(
        page.contains("HUB-1") && page.contains("rejected"),
        "{page}"
    );
    assert!(app
        .find_by_texts(
            "ppap.element",
            &[("element", "design_records"), ("file", "hub-100.pdf")]
        )
        .is_some());
    assert!(app
        .find_by_texts(
            "ppap.element",
            &[("element", "dfmea"), ("status", "not_applicable")]
        )
        .is_some());
    let again = run(&mut app, format!("import-ppap \"{}\"", ppap.display()));
    assert!(
        again.output.stdout.contains("0 commands accepted"),
        "{}",
        again.output.stdout
    );

    // Refusals, and the journal alone brings it all back.
    for line in [
        "import-fmea nothing.json".to_owned(),
        format!("import-fmea \"{}\"", ppap.display()),
        format!("import-ppap \"{}\"", fmea.display()),
    ] {
        assert_eq!(run(&mut app, line).output.exit_code, cli::USAGE_EXIT_CODE);
    }
    let mut replayed = DemoApp::new();
    session::replay_journal(&mut replayed, &journal).unwrap();
    assert_eq!(
        replayed.export_container().unwrap().0,
        app.export_container().unwrap().0
    );
    std::fs::remove_dir_all(&directory).ok();
}

#[test]
fn the_buzz_news_tells_what_needs_attention_and_one_piece_of_advice() {
    let mut app = DemoApp::new();
    let quiet = app.buzz_news(4, 0);
    assert_eq!(quiet.len(), 2, "{quiet:?}");
    assert!(quiet[0].starts_with("All quiet") && quiet[1].starts_with("Tip: "));
    for line in QUALITY_SCENARIO.lines() {
        run_ok(&mut app, line);
    }
    run_ok(
        &mut app,
        "add-failure-mode q-0011 \"Cycle too long\" --effect=\"Part too hard\" --effect-level=local --severity=9",
    );
    let news = app.buzz_news(4, 1);
    assert!(news.len() <= 5);
    assert!(news.last().unwrap().starts_with("Tip: "));
    assert_ne!(news.last(), quiet.last());
    assert_eq!(
        news,
        app.buzz_news(4, 1),
        "the same state gives the same news"
    );
}

#[test]
fn claims_are_sorted_by_the_pattern_of_the_defect_and_a_repeating_pattern_is_a_finding() {
    use crate::claims_model::pattern_of;
    for (words, pattern) in [
        ("Dimension deviation - part out of tolerance", "dimension"),
        ("Surface defect - blisters on the part", "surface"),
        ("Bad winding of the coil", "winding"),
        ("Short coil", "length"),
        ("Burnt lumps on the part", "burnt"),
        ("Uneven coating", "coating"),
        ("The part is deformed", "deformed"),
        ("Wrongly packed - cartons are missing", "packaging"),
        ("The seal is out of tolerance", "dimension"),
        ("Something nobody named", "other"),
    ] {
        assert_eq!(pattern_of(words), pattern, "{words}");
    }

    let mut app = DemoApp::new();
    for (title, extra) in [
        ("Surface blisters", ""),
        ("Out of tolerance", " --line=\"Line-1\" --work-order=7001"),
        ("Dimension too small", ""),
        ("Dimension too large", ""),
        ("Marks on the part", " --pattern=other"),
    ] {
        run_ok(
            &mut app,
            &format!("add-claim \"{title}\" --customer=Acme --received=2026-12-01{extra}"),
        );
    }
    assert!(run_rejected(
        &mut app,
        "add-claim X --customer=Acme --received=2026-12-01 --pattern=loud"
    )
    .contains("is not a pattern"));
    let page = app.page("claims", None).unwrap();
    // The list is grouped by pattern in the quality team's order: dimension claims come
    // after nothing of length/winding, and the named pattern is kept.
    let patterns = page.tables[0]
        .rows
        .iter()
        .map(|row| row.cells[1].plain())
        .collect::<Vec<_>>();
    assert_eq!(
        patterns,
        [
            "Surface defect",
            "Dimension deviation",
            "Dimension deviation",
            "Dimension deviation",
            "Other"
        ]
        .map(String::from)
    );
    let by_pattern = page
        .tables
        .iter()
        .find(|table| table.title == "Claims by pattern")
        .expect("the table of patterns");
    assert_eq!(by_pattern.rows.len(), 3);
    assert!(page.findings.iter().any(|finding| finding
        .items
        .iter()
        .any(|item| item.starts_with("Dimension deviation: 3 claims"))));
}

#[test]
fn a_notice_and_a_decision_are_made_from_the_claim_and_the_production_order_it_is_linked_to() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"register-asset --identity-label="Line L-1" --asset-class=machine --serial-number=L1"#,
    );
    let made = run_ok(
        &mut app,
        r#"add-production-order "Housing run" --product=Housing --quantity=500 --due=2026-12-20 --machine=asset-0001"#,
    );
    let order = made
        .split_whitespace()
        .find(|word| word.starts_with("q-"))
        .unwrap()
        .trim_end_matches(':')
        .to_owned();
    run_ok(&mut app, &format!("report-production {order} 400"));
    assert!(run_rejected(
        &mut app,
        "add-claim Rattle --customer=Acme --received=2026-12-01 --order=q-9999"
    )
    .contains("is not a production order"));
    let claim_made = run_ok(
        &mut app,
        &format!(
            r#"add-claim "Surface blisters" --customer=Acme --received=2026-12-01 --quantity=150 --description="Blisters on the surface" --order={order}"#
        ),
    );
    let claim = claim_made
        .split_whitespace()
        .find(|word| word.starts_with("q-") && word != &order)
        .unwrap()
        .trim_end_matches(':')
        .to_owned();

    // The notice takes what was made from the order and what was claimed from the claim.
    assert!(run_rejected(&mut app, &format!("issue-notice {claim}")).contains("--date is required"));
    assert!(run_rejected(
        &mut app,
        &format!("issue-notice {claim} --date=2026-12-02 --kind=loud")
    )
    .contains("not a kind of notice"));
    run_ok(
        &mut app,
        &format!(
            r#"issue-notice {claim} --date=2026-12-02 --informed="Shift leader, Line leader" --by=Quality"#
        ),
    );
    run_ok(
        &mut app,
        &format!("issue-notice {claim} --date=2026-12-09 --kind=scrap"),
    );
    // A decision: a justified claim needs the credit note.
    assert!(run_rejected(
        &mut app,
        &format!("record-decision {claim} --date=2026-12-05 --justified=yes")
    )
    .contains("needs --credit"));
    assert!(run_rejected(
        &mut app,
        &format!("record-decision {claim} --date=2026-12-05 --justified=maybe")
    )
    .contains("yes or no"));
    run_ok(
        &mut app,
        &format!(
            r#"record-decision {claim} --date=2026-12-05 --justified=yes --credit=472.65 --actions="Operators warned, defect catalogue made""#
        ),
    );
    let page = app.page("claims", Some(&claim)).unwrap();
    let notices = page
        .tables
        .iter()
        .find(|table| table.title.starts_with("Notices of"))
        .expect("notices");
    let first = notices.rows[0].cells[1].plain();
    assert!(
        first.contains("1-2026") && first.contains("made 400") && first.contains("claimed 150"),
        "{first}"
    );
    assert!(notices.rows[1].cells[1].plain().contains("2-2026"));
    let decisions = page
        .tables
        .iter()
        .find(|table| table.title.starts_with("Decisions of"))
        .expect("decisions");
    let said = decisions.rows[0].cells[2].plain();
    assert!(
        said.contains("justified due to: Surface defect")
            && said.contains("credit note of 472.65")
            && said.contains("part Housing")
            && said.contains("8D not demanded"),
        "{said}"
    );
    // The page offers the buttons for both.
    assert!(page
        .actions
        .iter()
        .any(|action| action.label == "Issue notice"));
}

#[test]
fn the_application_makes_its_own_pdf_reports_of_pages_claims_notices_and_minutes() {
    fn has(bytes: &[u8], text: &[u8]) -> bool {
        bytes.windows(text.len()).any(|window| window == text)
    }
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"register-asset --identity-label="Line L-1" --asset-class=machine --serial-number=L1"#,
    );
    let made = run_ok(
        &mut app,
        r#"add-production-order "Housing run" --product=Housing --quantity=500 --due=2026-12-20 --machine=asset-0001"#,
    );
    let order = made
        .split_whitespace()
        .find(|word| word.starts_with("q-"))
        .unwrap()
        .trim_end_matches(':')
        .to_owned();
    run_ok(&mut app, &format!("report-production {order} 400"));
    let claim_made = run_ok(
        &mut app,
        &format!(
            r#"add-claim "Surface blisters" --customer=Acme --received=2026-12-01 --quantity=150 --description="Blisters on the surface" --order={order}"#
        ),
    );
    let claim = claim_made
        .split_whitespace()
        .find(|word| word.starts_with("q-") && *word != order)
        .unwrap()
        .trim_end_matches(':')
        .to_owned();
    run_ok(
        &mut app,
        &format!(
            r#"issue-notice {claim} --date=2026-12-02 --informed="Shift leader, Line leader""#
        ),
    );
    run_ok(
        &mut app,
        &format!(
            r#"record-decision {claim} --date=2026-12-05 --justified=yes --credit=472.65 --actions="Operators warned""#
        ),
    );

    // Any page, as it is shown.
    let (name, page) = app.report("page", "claims", None).unwrap();
    assert_eq!(name, "claims.pdf");
    assert!(page.starts_with(b"%PDF-1.4") && has(&page, b"Customer Claims"));
    assert!(has(&page, b"Claims by pattern"));
    // The claim report: the facts, the ten steps, the notice and the decision.
    let (name, report) = app.report("record", &claim, None).unwrap();
    assert_eq!(name, format!("claim-{claim}.pdf"));
    assert!(has(&report, b"Surface blisters") && has(&report, b"Housing run"));
    assert!(has(&report, b"1-1 Information") && has(&report, b"Notices of poor quality"));
    // The notice names the number of the year and the people to sign.
    let notice = app.page("claims", Some(&claim)).unwrap().tables[3].rows[0]
        .id
        .clone();
    let (name, paper) = app.report("record", &notice, None).unwrap();
    assert_eq!(name, "notice-1-2026.pdf");
    assert!(
        has(&paper, b"POOR QUALITY") && has(&paper, b"Shift leader") && has(&paper, b"Line leader")
    );
    let (name, minutes) = app.report("minutes", "2026-12-05", None).unwrap();
    assert_eq!(name, "minutes-2026-12-05.pdf");
    assert!(has(&minutes, b"Conclusion 1"));
    assert!(has(&minutes, b"We propose a credit note of 472.65"));
    // The same decision found by its own id gives the same minutes.
    let decision = app
        .page("claims", Some(&claim))
        .unwrap()
        .tables
        .iter()
        .find(|t| t.title.starts_with("Decisions of"))
        .unwrap()
        .rows[0]
        .id
        .clone();
    let check = |bytes: &[u8]| {
        let text = crate::documents::extract_bytes("pdf", bytes)
            .unwrap()
            .text();
        crate::pdf::read_trace(&text).unwrap().2
    };
    let by_id = app.report("record", &decision, None).unwrap().1;
    assert_eq!(
        check(&by_id),
        check(&minutes),
        "the same pages, traced to what was asked"
    );
    assert_eq!(
        app.report("page", "claims", None).unwrap().1,
        page,
        "the same facts give the same bytes"
    );

    assert!(app
        .report("minutes", "2026-01-01", None)
        .unwrap_err()
        .contains("no decision"));
    assert!(app
        .report("poster", "x", None)
        .unwrap_err()
        .contains("not a kind of report"));
    assert!(app.report("record", "q-9999", None).is_err());

    // The command writes the file.
    let file = std::env::temp_dir().join(format!("open-eqms-report-{}.pdf", std::process::id()));
    let said = run_ok(
        &mut app,
        &format!("report minutes 2026-12-05 --file={}", file.display()),
    );
    assert!(said.contains("wrote the report"));
    let (_, minutes_for_owner) = app
        .sending_to("owner", |app| app.report("minutes", "2026-12-05", None))
        .unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), minutes_for_owner);
    let _ = std::fs::remove_file(&file);
    assert_eq!(run_line(&mut app, "report").exit_code, cli::USAGE_EXIT_CODE);
}

#[test]
fn the_production_plan_has_work_orders_mixes_planned_dates_and_shift_outcomes() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"add-production-order "Profile run" --product="P-100" --quantity=1000 --due=2026-12-20 --work-order=DN-4711 --mix=M-36 --line="Line-1" --start=2026-12-14 --end=2026-12-16"#,
    );
    let order = "q-0001";
    let before = run_line(&mut app, "report-shift q-0001 --date=2026-12-14 --shift=1");
    assert_ne!(before.exit_code, 0, "the outcome is required");
    let late = run_line(
        &mut app,
        r#"add-production-order "Late" --product=X --quantity=1 --due=2026-12-20 --start=2026-12-16 --end=2026-12-14"#,
    );
    assert!(late.stdout.contains("before --start") || late.stderr.contains("before --start"));
    run_ok(
        &mut app,
        &format!("report-shift {order} --date=2026-12-14 --shift=1 --outcome=partial --quantity=300 --note=\"Tool change\""),
    );
    run_ok(
        &mut app,
        &format!("report-shift {order} --date=2026-12-14 --shift=2 --outcome=continues"),
    );
    let bad = run_line(
        &mut app,
        &format!("report-shift {order} --date=2026-12-14 --shift=3 --outcome=great"),
    );
    assert_ne!(bad.exit_code, 0);
    let page = app.page("production", None).unwrap();
    let plan = page
        .tables
        .iter()
        .find(|t| t.title == "Production plan")
        .unwrap();
    let cells = plan.rows[0]
        .cells
        .iter()
        .map(|c| c.plain())
        .collect::<Vec<_>>();
    assert!(cells.contains(&"DN-4711".to_owned()) && cells.contains(&"M-36".to_owned()));
    assert!(
        cells.contains(&"2026-12-14 shift 2: continues".to_owned()),
        "{cells:?}"
    );
    let shifts = page
        .tables
        .iter()
        .find(|t| t.title == "Shift reports")
        .unwrap();
    assert_eq!(shifts.rows.len(), 2);
    assert!(page.actions.iter().any(|a| a.label == "Report shift"));
}

#[test]
fn the_meetings_keep_the_daily_production_log_and_the_weekly_quality_events() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"add-production-order "Profile run" --product=P1 --quantity=100 --due=2026-12-20 --work-order=DN-1"#,
    );
    run_ok(
        &mut app,
        r#"log-meeting-item "Bad winding; 35 kg of scrap" --meeting=production --date=2026-12-07 --discussed=2026-12-08 --kind=profile --line="Line-4" --product=P-200 --shift=2 --status=not_realised --responsible=Person-A --department=Production --plan=2026-12-07 --downtime=70 --order=q-0001"#,
    );
    run_ok(
        &mut app,
        r#"log-meeting-item "Shower failure" --meeting=production --date=2026-12-07 --kind=line --line="Line-4" --responsible=Person-B --downtime=480"#,
    );
    run_ok(
        &mut app,
        r#"log-meeting-item "Blue rolls: customer claim" --meeting=quality --date=2026-12-07 --kind=event --customer=Customer-B --work-order=DN-35 --responsible=Quality --department=Quality --plan=2026-12-14"#,
    );
    assert_ne!(
        run_line(
            &mut app,
            "log-meeting-item X --meeting=weekly --date=2026-12-07"
        )
        .exit_code,
        0
    );
    assert_ne!(
        run_line(
            &mut app,
            "log-meeting-item X --meeting=quality --date=7.12.2026"
        )
        .exit_code,
        0
    );
    run_ok(
        &mut app,
        "close-meeting-item q-0003 --done=2026-12-08 --status=realised --comment=\"Checked\"",
    );
    assert!(
        run_line(&mut app, "close-meeting-item q-0003 --done=2026-12-09")
            .stdout
            .contains("already closed")
            || run_line(&mut app, "close-meeting-item q-0003 --done=2026-12-09")
                .stderr
                .contains("already closed")
    );
    let page = app.page("meetings", None).unwrap();
    let kpi = |label: &str| {
        page.kpis
            .iter()
            .find(|k| k.label == label)
            .unwrap()
            .value
            .clone()
    };
    assert_eq!((kpi("Items").as_str(), kpi("Open").as_str()), ("3", "2"));
    assert_eq!(kpi("Standstill"), "550");
    assert_eq!(kpi("Work orders not made in full"), "1");
    let titles = page
        .tables
        .iter()
        .map(|t| t.title.as_str())
        .collect::<Vec<_>>();
    assert!(titles.contains(&"Open from the daily production meeting"));
    assert!(titles.contains(&"Open from the weekly quality meeting"));
    assert!(titles.contains(&"Standstill by line"));
    assert!(app.page("meetings", Some("q-9999")).is_err());
    assert!(app
        .report("page", "meetings", None)
        .unwrap()
        .1
        .starts_with(b"%PDF"));
}

#[test]
fn customers_have_codes_and_their_orders_are_followed_to_delivery() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"add-customer Customer-A --code=K-1040 --country=SI --contact="J. Novak""#,
    );
    assert_ne!(
        run_line(&mut app, "add-customer Other --code=K-1040").exit_code,
        0,
        "codes are unique"
    );
    assert_ne!(run_line(&mut app, "add-customer NoCode").exit_code, 0);
    run_ok(
        &mut app,
        r#"add-production-order "Run" --product=P1 --quantity=100 --due=2026-12-20 --work-order=DN-1"#,
    );
    // The customer may be named by its code.
    run_ok(
        &mut app,
        r#"add-sales-order PO-7788 --customer=K-1040 --date=2026-12-01 --product="P-100" --product-code=15801 --quantity=56000 --delivery=2026-12-22"#,
    );
    assert_ne!(
        run_line(&mut app, "add-sales-order PO-7788 --customer=q-0001 --date=2026-12-01 --product=X --quantity=1 --delivery=2026-12-22").exit_code,
        0,
        "the same order twice"
    );
    assert_ne!(
        run_line(&mut app, "add-sales-order PO-1 --customer=K-9999 --date=2026-12-01 --product=X --quantity=1 --delivery=2026-12-22").exit_code,
        0
    );
    let page = app.page("customers", None).unwrap();
    let kpi = |label: &str| {
        page.kpis
            .iter()
            .find(|k| k.label == label)
            .unwrap()
            .value
            .clone()
    };
    assert_eq!(kpi("Customers"), "1");
    assert_eq!(kpi("Open orders"), "1");
    assert_eq!(kpi("Pieces to deliver"), "56000");
    assert_eq!(kpi("No production order"), "1");
    // An order is made, then delivered; a delivered one stays so.
    assert_ne!(
        run_line(&mut app, "set-sales-order-status q-0003 delivered").exit_code,
        0
    );
    run_ok(
        &mut app,
        "set-sales-order-status q-0003 in_production --order=q-0002",
    );
    let page = app.page("customers", None).unwrap();
    assert_eq!(
        page.kpis
            .iter()
            .find(|k| k.label == "No production order")
            .unwrap()
            .value,
        "0"
    );
    run_ok(&mut app, "set-sales-order-status q-0003 delivered");
    assert_ne!(
        run_line(&mut app, "set-sales-order-status q-0003 cancelled").exit_code,
        0
    );
    let page = app.page("customers", None).unwrap();
    assert_eq!(
        page.kpis
            .iter()
            .find(|k| k.label == "Open orders")
            .unwrap()
            .value,
        "0"
    );
    let orders = &page.tables[1];
    assert_eq!(orders.rows[0].cells[2].plain(), "K-1040 Customer-A");
    assert!(app.page("customers", Some("q-9999")).is_err());
}

#[test]
fn pestel_and_swot_weigh_items_by_category_and_swot_can_come_from_a_pestel_factor() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"add-analysis-item "New packaging law" --method=pestel --category=legal --importance=5 --direction=negative --owner=Quality --review=2027-01-15"#,
    );
    run_ok(
        &mut app,
        r#"add-analysis-item "Energy price" --method=pestel --category=economic --importance=4"#,
    );
    run_ok(
        &mut app,
        r#"add-analysis-item "Recyclable profiles in demand" --method=swot --category=opportunity --importance=4 --from=q-0001"#,
    );
    run_ok(
        &mut app,
        r#"add-analysis-item "Skilled team" --method=swot --category=strength --owner=HR"#,
    );
    for bad in [
        r#"add-analysis-item X --method=pestel --category=strength"#,
        r#"add-analysis-item X --method=swot --category=legal"#,
        r#"add-analysis-item X --method=swot --category=threat --importance=9"#,
        r#"add-analysis-item X --method=swot --category=threat --from=q-0004"#,
        r#"add-analysis-item X --method=pestel --category=legal --from=q-0001"#,
        r#"add-analysis-item X --method=pestel --category=legal --direction=sideways"#,
        r#"add-analysis-item X --method=pestel --category=legal --review=soon"#,
    ] {
        assert_ne!(run_line(&mut app, bad).exit_code, 0, "{bad}");
    }
    let pestel = app.page("pestel", None).unwrap();
    assert_eq!(pestel.kpis[0].value, "2");
    assert_eq!(pestel.kpis[2].value, "1", "one without an owner");
    assert_eq!(
        pestel.tables[0].title, "Economic",
        "in the order of the letters, not of the records"
    );
    assert_eq!(pestel.tables[1].title, "Legal");
    assert_eq!(pestel.findings[0].items.len(), 4);
    let swot = app.page("swot", None).unwrap();
    assert_eq!(swot.tables.len(), 2);
    assert_eq!(swot.tables[0].title, "Strength");
    assert!(
        app.page("swot", Some("q-0001")).is_err(),
        "q-0001 is a PESTEL item"
    );
    assert!(app.page("pestel", Some("q-0001")).is_ok());
}

#[test]
fn stock_is_issued_first_in_first_out_and_a_deviation_needs_its_reason() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        "receive-lot Granulate --lot=L-2 --date=2026-12-05 --quantity=500 --location=A1",
    );
    run_ok(
        &mut app,
        "receive-lot Granulate --lot=L-1 --date=2026-12-01 --quantity=300",
    );
    run_ok(
        &mut app,
        "receive-lot Pigment --lot=P-1 --date=2026-12-03 --quantity=50",
    );
    assert_ne!(
        run_line(
            &mut app,
            "receive-lot Granulate --lot=L-1 --date=2026-12-02 --quantity=5"
        )
        .exit_code,
        0
    );
    assert_ne!(
        run_line(
            &mut app,
            "receive-lot Granulate --lot=L-9 --date=2026-12-02 --quantity=0"
        )
        .exit_code,
        0
    );
    // q-0001 is L-2 (newer), q-0002 is L-1 (older).
    let refused = run_line(&mut app, "issue-lot q-0001 100 --date=2026-12-06");
    assert_ne!(refused.exit_code, 0);
    assert!(format!("{}{}", refused.stdout, refused.stderr).contains("first in, first out"));
    run_ok(&mut app, "issue-lot q-0002 300 --date=2026-12-06");
    assert_ne!(
        run_line(&mut app, "issue-lot q-0002 1 --date=2026-12-06").exit_code,
        0,
        "used up"
    );
    // The older lot is used up now, so the newer one goes without a reason.
    run_ok(&mut app, "issue-lot q-0001 100 --date=2026-12-07");
    let page = app.page("inventory", None).unwrap();
    let kpi = |label: &str| {
        page.kpis
            .iter()
            .find(|k| k.label == label)
            .unwrap()
            .value
            .clone()
    };
    assert_eq!(kpi("Lots in stock"), "2");
    assert_eq!(kpi("Units in stock"), "450");
    assert_eq!(kpi("FIFO deviations"), "0");
    // A deviation: an older lot is left and the reason is given.
    run_ok(
        &mut app,
        "receive-lot Pigment --lot=P-0 --date=2026-11-20 --quantity=10",
    );
    run_ok(
        &mut app,
        "issue-lot q-0003 5 --date=2026-12-08 --reason=\"Customer asked for the lot\"",
    );
    let page = app.page("inventory", None).unwrap();
    assert_eq!(
        page.kpis
            .iter()
            .find(|k| k.label == "FIFO deviations")
            .unwrap()
            .value,
        "1"
    );
    let stock = &page.tables[0];
    let next = stock
        .rows
        .iter()
        .filter(|r| r.cells.last().unwrap().plain() == "[issue next]")
        .count();
    assert_eq!(next, 2, "one lot to issue next per material in stock");
    assert!(page.tables[1]
        .rows
        .iter()
        .any(|r| r.cells[5].plain().contains("Customer asked")));
}

#[test]
fn the_register_of_documents_between_departments_loads_a_usual_set_once() {
    let mut app = DemoApp::new();
    assert!(app.page("departmentdocs", None).unwrap().findings[0]
        .title
        .contains("Load usual documents"));
    run_ok(
        &mut app,
        r#"add-department-document "Scrap approval" --from=Quality --to="Production, Planning" --when=weekly"#,
    );
    assert_ne!(
        run_line(
            &mut app,
            r#"add-department-document "Scrap approval" --from=Quality --to=Production"#
        )
        .exit_code,
        0,
        "twice"
    );
    assert_ne!(
        run_line(&mut app, r#"add-department-document X --from=Quality"#).exit_code,
        0
    );
    let said = run_ok(&mut app, "load-department-documents");
    assert!(said.contains("loaded 26"), "{said}");
    let again = run_ok(&mut app, "load-department-documents");
    assert!(
        again.contains("loaded 0") && again.contains("26 were"),
        "{again}"
    );
    let page = app.page("departmentdocs", None).unwrap();
    assert_eq!(page.kpis[0].value, "27");
    let made = page.kpis[1].value.parse::<usize>().unwrap();
    assert!(made > 10 && made < 27, "{made}");
    assert_eq!(page.tables[0].rows.len(), 27);
    assert!(page.tables[1]
        .rows
        .iter()
        .any(|row| row.cells[0].plain() == "Quality"));
    assert!(app
        .report("page", "departmentdocs", None)
        .unwrap()
        .1
        .starts_with(b"%PDF"));
}

#[test]
fn the_whole_application_is_one_html_file_that_holds_its_container_and_has_no_script() {
    let mut app = DemoApp::new();
    run_ok(&mut app, r#"add-customer Customer-A --code=K-1040"#);
    run_ok(
        &mut app,
        r#"add-production-order "Run" --product=P1 --quantity=10 --due=2026-12-20 --work-order=DN-1"#,
    );
    run_ok(
        &mut app,
        r#"add-analysis-item "Energy price" --method=pestel --category=economic"#,
    );
    let (html, objects) = app.export_html().unwrap();
    assert_eq!(objects, 3);
    assert!(html.starts_with("<!DOCTYPE html>") && !html.contains("<script"));
    for wanted in [
        "id=\"p-home\"",
        "id=\"p-production\"",
        "id=\"p-customers\"",
        "id=\"p-pestel\"",
        "K-1040",
        "DN-1",
        "href=\"#p-claims\"",
        "id=\"t-menu\"",
        "id=\"t-ctx\"",
        "3 objects",
    ] {
        assert!(html.contains(wanted), "{wanted}");
    }
    assert!(
        !html.contains("http://") || !html.contains("src=\"http"),
        "no network"
    );
    // The same state gives the same file.
    assert_eq!(app.export_html().unwrap().0, html);
    // The container inside is the shared container, and a file made so is taken in again.
    let (json, _) = app.export_container().unwrap();
    assert_eq!(
        crate::html_export::container_in_html(&html).as_deref(),
        Some(json.as_str())
    );
    assert_eq!(
        crate::container_import::commands_of_text(&html).unwrap(),
        crate::container_import::commands_of_text(&json).unwrap()
    );
    assert!(crate::html_export::container_in_html("<p>another page</p>").is_none());
}

#[test]
fn inspections_calibration_deliveries_and_the_management_review_are_recorded_and_printed() {
    fn has(bytes: &[u8], text: &[u8]) -> bool {
        bytes.windows(text.len()).any(|window| window == text)
    }
    let mut app = DemoApp::new();
    // Receiving inspection: what is not accepted needs its findings.
    run_ok(
        &mut app,
        r#"add-receiving-inspection Granulate --supplier=Acme --date=2026-12-02 --delivered=500 --checked=50 --result=accepted --delivery-note=LS-9 --inspector=Novak"#,
    );
    assert_ne!(run_line(&mut app, "add-receiving-inspection G --supplier=A --date=2026-12-02 --delivered=5 --checked=5 --result=rejected").exit_code, 0);
    assert_ne!(run_line(&mut app, "add-receiving-inspection G --supplier=A --date=2026-12-02 --delivered=5 --checked=9 --result=accepted").exit_code, 0);
    run_ok(
        &mut app,
        r#"add-receiving-inspection Pigment --supplier=Dye --date=2026-12-03 --delivered=20 --checked=20 --result=rejected --findings="Wrong shade""#,
    );
    // Checks of a sample: a measurement is judged by its limits.
    run_ok(&mut app, "add-sample-check Width --kind=measurement --subject=P-100 --sample=1 --date=2026-12-04 --nominal=12 --lower=11.9 --upper=12.1 --measured=12.05 --unit=mm");
    run_ok(&mut app, "add-sample-check Width --kind=measurement --subject=P-100 --sample=2 --date=2026-12-04 --lower=11.9 --upper=12.1 --measured=12.3 --unit=mm");
    run_ok(&mut app, "add-sample-check Surface --kind=visual --subject=P-100 --sample=1 --date=2026-12-04 --result=pass");
    assert_ne!(run_line(&mut app, "add-sample-check W --kind=measurement --subject=P --sample=1 --date=2026-12-04 --lower=1 --upper=2 --measured=1.5 --result=fail").exit_code, 0, "contradicts its limits");
    assert_ne!(run_line(&mut app, "add-sample-check W --kind=measurement --subject=P --sample=1 --date=2026-12-04 --measured=1.5").exit_code, 0, "no limits");
    assert_ne!(
        run_line(
            &mut app,
            "add-sample-check W --kind=visual --subject=P --sample=1 --date=2026-12-04"
        )
        .exit_code,
        0,
        "visual needs a result"
    );
    // Calibration.
    run_ok(&mut app, "add-calibration Caliper-7 --date=2026-01-10 --next=2027-01-10 --result=pass --standard=GB-1 --by=Lab");
    run_ok(
        &mut app,
        "add-calibration Caliper-7 --date=2026-12-01 --next=2027-12-01 --result=adjusted --by=Lab",
    );
    assert_ne!(
        run_line(
            &mut app,
            "add-calibration X --date=2026-12-01 --next=2026-11-01 --result=pass"
        )
        .exit_code,
        0
    );
    // A delivery on an order of a customer; the last pieces close the order.
    run_ok(&mut app, "add-customer Customer-A --code=K-1040");
    run_ok(&mut app, "add-sales-order PO-1 --customer=K-1040 --date=2026-12-01 --product=Profile --quantity=100 --delivery=2026-12-20");
    let order = "q-0009";
    run_ok(
        &mut app,
        &format!(
            "add-delivery LS-1 --order={order} --date=2026-12-10 --quantity=60 --carrier=Fast"
        ),
    );
    assert_ne!(
        run_line(
            &mut app,
            &format!("add-delivery LS-2 --order={order} --date=2026-12-11 --quantity=50")
        )
        .exit_code,
        0,
        "more than ordered"
    );
    let last = run_ok(
        &mut app,
        &format!("add-delivery LS-2 --order={order} --date=2026-12-11 --quantity=40"),
    );
    assert!(last.contains("the order is delivered"), "{last}");
    assert_ne!(
        run_line(
            &mut app,
            &format!("add-delivery LS-3 --order={order} --date=2026-12-12 --quantity=1")
        )
        .exit_code,
        0
    );
    run_ok(
        &mut app,
        r#"add-management-review "Annual review" --date=2026-12-15 --attendees="CEO, Quality" --decisions="Invest in a new line" --next=2027-12-15"#,
    );

    let results = app.page("testresults", None).unwrap();
    assert_eq!(results.kpis[1].value, "1", "one delivery rejected");
    assert_eq!(results.kpis[3].value, "1", "one check failed");
    assert_eq!(results.findings.len(), 1);
    let calibration = app.page("calibration", None).unwrap();
    assert_eq!(calibration.kpis[0].value, "1");
    assert_eq!(
        calibration.tables[0].rows[0].cells[3].plain(),
        "2027-12-01",
        "the latest calibration decides"
    );
    let delivery = app.page("delivery", None).unwrap();
    assert_eq!(
        (
            delivery.kpis[0].value.as_str(),
            delivery.kpis[1].value.as_str(),
            delivery.kpis[2].value.as_str()
        ),
        ("2", "100", "0")
    );
    assert_eq!(
        app.page("managementreview", None).unwrap().kpis[0].value,
        "1"
    );

    // The printed forms.
    let id_of = |app: &mut DemoApp, page: &str, table: usize, row: usize| {
        app.page(page, None).unwrap().tables[table].rows[row]
            .id
            .clone()
    };
    let receiving = id_of(&mut app, "testresults", 0, 0);
    let paper = app.report("record", &receiving, None).unwrap().1;
    assert!(has(&paper, b"Receiving inspection report") && has(&paper, b"Novak"));
    let sample = id_of(&mut app, "testresults", 1, 0);
    let (name, paper) = app.report("record", &sample, None).unwrap();
    assert_eq!(name, "checks-P-100-2026-12-04.pdf");
    assert!(
        has(&paper, b"Visual inspection and measurement report")
            && has(&paper, b"1 of 3 checks failed")
    );
    let calibrated = id_of(&mut app, "calibration", 0, 0);
    assert!(has(
        &app.report("record", &calibrated, None).unwrap().1,
        b"History of this equipment"
    ));
    let note = id_of(&mut app, "delivery", 0, 0);
    let (name, paper) = app.report("record", &note, None).unwrap();
    assert_eq!(name, "delivery-LS-1.pdf");
    assert!(has(&paper, b"Delivery note") && has(&paper, b"K-1040 Customer-A"));
    assert!(has(
        &app.report("record", order, None).unwrap().1,
        b"Order confirmation"
    ));
    let review = id_of(&mut app, "managementreview", 0, 0);
    assert!(has(
        &app.report("record", &review, None).unwrap().1,
        b"Invest in a new line"
    ));
}

#[test]
fn meetings_show_effectiveness_and_the_5m_causes_and_scrap_has_a_pareto() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"add-production-order "Run" --product=P --quantity=100 --due=2026-12-20"#,
    );
    run_ok(&mut app, "report-scrap q-0001 60 --reason=setup");
    run_ok(&mut app, "report-scrap q-0001 30 --reason=tool");
    run_ok(&mut app, "report-scrap q-0001 10 --reason=material");
    let production = app.page("production", None).unwrap();
    let pareto = production
        .tables
        .iter()
        .find(|t| t.title == "Scrap by reason")
        .unwrap();
    let cumulative = pareto
        .rows
        .iter()
        .map(|r| r.cells[3].plain())
        .collect::<Vec<_>>();
    assert!(
        cumulative[0].ends_with("60%")
            && cumulative[1].ends_with("90%")
            && cumulative[2].ends_with("100%"),
        "{cumulative:?}"
    );
    run_ok(&mut app, "log-meeting-item A --meeting=production --date=2026-12-07 --status=realised --cause=machine --downtime=30");
    run_ok(&mut app, "log-meeting-item B --meeting=production --date=2026-12-07 --status=not_realised --cause=machine --downtime=90");
    run_ok(
        &mut app,
        "log-meeting-item C --meeting=production --date=2026-12-07 --status=realised --cause=man",
    );
    assert_ne!(
        run_line(
            &mut app,
            "log-meeting-item D --meeting=production --date=2026-12-07 --cause=weather"
        )
        .exit_code,
        0
    );
    let page = app.page("meetings", None).unwrap();
    assert_eq!(
        page.kpis
            .iter()
            .find(|k| k.label == "Effectiveness")
            .unwrap()
            .value,
        "67%"
    );
    let by = page
        .tables
        .iter()
        .find(|t| t.title.starts_with("By cause"))
        .unwrap();
    assert_eq!(by.rows[0].cells[0].plain(), "machine");
    assert_eq!(by.rows[0].cells[2].plain(), "120");
}

#[test]
fn customers_and_the_meeting_logs_come_in_from_csv_lists_by_the_names_of_their_columns() {
    use crate::journal::Journal;
    let directory = std::env::temp_dir().join(format!("open-eqms-lists-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let write = |name: &str, text: &str| {
        let path = directory.join(name);
        std::fs::write(&path, text).unwrap();
        path.display().to_string()
    };
    // A few lines of rules above the header, as workbooks have them.
    let customers = write(
        "customers.csv",
        "List of customers;;\nCustomer name;Code;Country\nCustomer-A;K-1040;SI\nAcme;K-2001;DE\n;;\nNo code;;\n",
    );
    let daily = write(
        "daily.csv",
        "Raised;Kind;Product;Shift;Activity;Status;Responsible
45298;line;P-1;2;\"Shower failure; 480' standstill.\";not realised;Person-A
7.1.2024;profile;P-2;1;Moulding;realised;Person-B
unknown;line;P-3;1;No date;realised;Person-B
",
    );
    let events = write(
        "events.csv",
        "Raised;Topic;Discussed;Responsible;Status\n2024-01-08;Customer claim;12.1.2024;Person-A;partly\n",
    );
    let mut app = DemoApp::new();
    let journal = Journal::at(directory.join("state.journal"));
    let run = |app: &mut DemoApp, line: &str| {
        let args = cli::split_command_line(line).unwrap();
        session::run_recorded(app, &journal, &args)
    };
    let said = run(&mut app, &format!("import-customers \"{customers}\""));
    assert_eq!(said.output.exit_code, 0, "{}", said.output.stdout);
    assert!(
        said.output.stdout.contains("2 of 2 entries"),
        "{}",
        said.output.stdout
    );
    assert_eq!(app.page("customers", None).unwrap().kpis[0].value, "2");
    // A file without the columns is told what is missing.
    let wrong = run(&mut app, &format!("import-meetings \"{customers}\""));
    assert_ne!(wrong.output.exit_code, 0);
    assert!(
        wrong
            .output
            .stderr
            .contains("no line of the file names the columns"),
        "{}",
        wrong.output.stderr
    );
    let said = run(&mut app, &format!("import-meetings \"{daily}\""));
    assert!(
        said.output.stdout.contains("2 of 2 entries"),
        "{}",
        said.output.stdout
    );
    let said = run(&mut app, &format!("import-events \"{events}\""));
    assert!(
        said.output.stdout.contains("1 of 1 entries"),
        "{}",
        said.output.stdout
    );
    let page = app.page("meetings", None).unwrap();
    let all = page
        .tables
        .iter()
        .flat_map(|t| &t.rows)
        .map(|r| {
            r.cells
                .iter()
                .map(|c| c.plain())
                .collect::<Vec<_>>()
                .join("|")
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        all.contains("2024-01-07"),
        "the Excel day number became a date: {all}"
    );
    assert!(
        page.kpis
            .iter()
            .any(|k| k.label == "Standstill" && k.value == "480"),
        "{:?}",
        page.kpis
            .iter()
            .map(|k| (&k.label, &k.value))
            .collect::<Vec<_>>()
    );
    // A replay of the journal needs no file.
    let mut replayed = DemoApp::new();
    session::replay_journal(&mut replayed, &journal).unwrap();
    assert_eq!(replayed.page("customers", None).unwrap().kpis[0].value, "2");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_claim_names_a_customer_of_the_list_by_name_and_code() {
    let mut app = DemoApp::new();
    run_ok(&mut app, "add-customer Customer-A --code=K-1040");
    let said = run_ok(
        &mut app,
        "add-claim \"Burrs\" --customer=K-1040 --received=2026-12-01",
    );
    assert!(!said.is_empty());
    run_ok(
        &mut app,
        "add-claim \"Scratch\" --customer=\"Somebody Else\" --received=2026-12-02",
    );
    let claims = app.page("claims", None).unwrap();
    let text = claims
        .tables
        .iter()
        .flat_map(|t| &t.rows)
        .map(|r| {
            r.cells
                .iter()
                .map(|c| c.plain())
                .collect::<Vec<_>>()
                .join("|")
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        text.contains("Customer-A (K-1040)") && text.contains("Somebody Else"),
        "{text}"
    );
}

#[test]
fn a_lot_is_traced_to_the_production_orders_it_went_into_and_the_claims_on_them() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"add-production-order "Run" --product=P --quantity=100 --due=2026-12-20"#,
    );
    run_ok(
        &mut app,
        "receive-lot Granulate --lot=L-1 --date=2026-12-01 --quantity=300",
    );
    run_ok(
        &mut app,
        "receive-lot Granulate --lot=L-2 --date=2026-12-02 --quantity=300",
    );
    run_ok(
        &mut app,
        "issue-lot q-0002 100 --date=2026-12-06 --order=q-0001",
    );
    run_ok(
        &mut app,
        "add-claim Rattle --customer=Acme --received=2026-12-10 --order=q-0001",
    );
    let page = app.page("inventory", None).unwrap();
    let trace = page
        .tables
        .iter()
        .find(|t| t.title.starts_with("Traceability"))
        .expect("traceability table");
    assert_eq!(trace.rows.len(), 1, "only the lot that went into an order");
    let cells = trace.rows[0]
        .cells
        .iter()
        .map(|c| c.plain())
        .collect::<Vec<_>>();
    assert!(
        cells[2].contains("q-0001") && cells[3].contains("q-"),
        "{cells:?}"
    );
}

#[test]
fn forms_offer_the_records_to_pick_instead_of_a_key_to_type() {
    use crate::view_model::FieldKind;
    let mut app = DemoApp::new();
    run_ok(&mut app, "add-customer Customer-A --code=K-1040");
    run_ok(
        &mut app,
        r#"add-production-order "Run" --product=P --quantity=100 --due=2026-12-20"#,
    );
    run_ok(&mut app, "add-sales-order PO-1 --customer=K-1040 --date=2026-12-01 --product=Profile --quantity=100 --delivery=2026-12-20");
    run_ok(
        &mut app,
        "add-analysis-item Energy --method=pestel --category=economic --importance=4",
    );
    let choices = |app: &mut DemoApp, button: &str, label_starts: &str| -> Vec<(String, String)> {
        let form = app.easy_form(None, button, false).unwrap();
        let field = form
            .fields()
            .into_iter()
            .find(|f| f.label.starts_with(label_starts))
            .unwrap_or_else(|| panic!("{button} has no {label_starts}"));
        match &field.kind {
            FieldKind::Choice(c) => c.clone(),
            other => panic!("{button}: {} is {other:?}, not a pick list", field.label),
        }
    };
    let customers = choices(&mut app, "New claim", "Customer");
    assert_eq!(
        customers,
        [("K-1040".to_owned(), "K-1040 Customer-A".to_owned())]
    );
    assert_eq!(
        choices(&mut app, "New claim", "Production order")[0].0,
        "q-0002"
    );
    assert_eq!(choices(&mut app, "Meeting item", "Customer")[0].0, "K-1040");
    assert_eq!(choices(&mut app, "New order", "Customer")[0].0, "K-1040");
    let sales = choices(&mut app, "New delivery", "Order of the customer");
    assert!(
        sales[0].1.contains("Customer-A") && sales[0].1.contains("PO-1"),
        "{sales:?}"
    );
    assert!(!choices(&mut app, "New SWOT item", "From the PESTEL factor").is_empty());
    // A form filled in from the picks gives a command that runs.
    let form = app.easy_form(None, "New claim", false).unwrap();
    let line = form
        .command_line(&[
            "Burrs".into(),
            "K-1040".into(),
            "2026-12-05".into(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            "q-0002".into(),
        ])
        .unwrap();
    run_ok(&mut app, &line);
}

#[test]
fn every_page_button_that_changes_data_opens_a_form() {
    let mut app = DemoApp::new();
    for line in QUALITY_SCENARIO.lines() {
        run_ok(&mut app, line);
    }
    let mut without = Vec::new();
    for id in crate::view_model::AVAILABLE_PAGES {
        let Ok(page) = app.page(id, None) else {
            continue;
        };
        for action in &page.actions {
            if let crate::actions::ActionClick::Prefill(command) =
                crate::actions::action_click(&action.command)
            {
                if !command.contains("<")
                    || crate::cli::is_mutating(
                        command.split_whitespace().next().unwrap_or_default(),
                    )
                {
                    without.push(format!("{id}: {} -> {}", action.label, command.trim()));
                }
            }
        }
    }
    assert!(
        without.is_empty(),
        "buttons that leave the person at a command line:\n{}",
        without.join("\n")
    );
}

#[test]
fn the_risk_evidence_and_8d_buttons_open_forms_with_pick_lists() {
    let mut app = DemoApp::new();
    for line in QUALITY_SCENARIO.lines() {
        run_ok(&mut app, line);
    }
    for button in [
        "Add evidence",
        "Rate cause",
        "Name the gauge",
        "New 8D",
        "Write step",
        "Add analysis",
        "Name root cause",
        "Close 8D",
        "New characteristic",
        "Assign to subject",
        "New dependency",
        "New subject",
    ] {
        match app.easy_form(None, button, false) {
            Ok(form) => assert!(!form.fields().is_empty(), "{button}"),
            Err(error) => assert!(error.starts_with("There is no"), "{button}: {error}"),
        }
    }
    run_ok(
        &mut app,
        r#"add-failure-mode q-0012 "Temperature too high" --effect="Soft parts" --effect-level=end --severity=7"#,
    );
    // A form filled in from the lists gives a command that runs.
    let form = app.easy_form(None, "New 8D", false).unwrap();
    let first = |f: &crate::view_model::FormField| match &f.kind {
        crate::view_model::FieldKind::Choice(c) => c[0].0.clone(),
        _ => "x".to_owned(),
    };
    let values = form
        .fields()
        .iter()
        .enumerate()
        .map(|(i, f)| if i == 0 { first(f) } else { "Novak".to_owned() })
        .collect::<Vec<_>>();
    run_ok(&mut app, &form.command_line(&values).unwrap());
    let close = app.easy_form(None, "Close 8D", false).unwrap();
    let id = first(close.fields()[0]);
    assert!(id.starts_with("q-"), "{id}");
}

#[test]
fn every_date_a_form_asks_for_has_a_calendar() {
    let mut app = DemoApp::new();
    for line in QUALITY_SCENARIO.lines() {
        run_ok(&mut app, line);
    }
    run_ok(&mut app, "add-customer Customer-A --code=K-1");
    run_ok(
        &mut app,
        r#"add-production-order Run --product=P --quantity=10 --due=2026-12-20"#,
    );
    run_ok(
        &mut app,
        "receive-lot Granulate --lot=L-1 --date=2026-12-01 --quantity=30",
    );
    run_ok(
        &mut app,
        r#"log-meeting-item Item --meeting=production --date=2026-12-07"#,
    );
    run_ok(
        &mut app,
        r#"add-claim Burrs --customer=K-1 --received=2026-12-01"#,
    );
    const DATES: [&str; 10] = [
        "date",
        "due",
        "next",
        "plan",
        "done",
        "discussed",
        "delivery",
        "received",
        "planned",
        "review",
    ];
    let (mut seen, mut without) = (0, std::collections::BTreeSet::new());
    let mut forms = app.workspace_start_forms(None).unwrap();
    for id in crate::view_model::AVAILABLE_PAGES {
        let Ok(page) = app.page(id, None) else {
            continue;
        };
        let select = page.first_row();
        for action in &page.actions {
            if let crate::actions::ActionClick::Form(button) =
                crate::actions::action_click(&action.command)
            {
                for selected in [None, select.as_deref()] {
                    forms.extend(app.easy_form(selected, button, false).ok());
                }
            }
        }
    }
    for button in [
        "New claim",
        "Issue lot",
        "Close item",
        "Meeting item",
        "Record decision",
        "Issue notice",
        "Step status",
        "Order status",
        "Report production",
        "Report scrap",
        "Report shift",
    ] {
        for select in ["q-0013", "q-0014", "q-0015", "q-0016", "q-0017"] {
            forms.extend(app.easy_form(Some(select), button, false).ok());
        }
    }
    for form in forms {
        for field in form.fields() {
            if let crate::view_model::FieldArg::Option(name) = field.arg {
                if DATES.contains(&name) && matches!(field.kind, crate::view_model::FieldKind::Text)
                {
                    seen += 1;
                    if !field.is_date() {
                        without.insert(format!("{}: {} (--{name})", form.label, field.label));
                    }
                }
            }
        }
    }
    assert!(seen > 20, "{seen}");
    assert!(
        without.is_empty(),
        "dates without a calendar:\n{}",
        without.into_iter().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn after_action_reviews_are_kept_and_claims_accumulate_month_by_month() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"add-record after-action-review "Line stop" --date=2026-12-07 --expected="Run to plan" --happened="Stood for a shift""#,
    );
    assert_ne!(
        run_line(
            &mut app,
            r#"add-record after-action-review X --date=2026-12-07"#
        )
        .exit_code,
        0,
        "what was expected and what happened are needed"
    );
    let page = app.page("aar", None).unwrap();
    assert_eq!(page.tables[0].rows.len(), 1);
    let id = page.tables[0].rows[0].id.clone();
    let (name, paper) = app.report("record", &id, None).unwrap();
    assert_eq!(name, "after-action-2026-12-07.pdf");
    assert!(paper.windows(17).any(|w| w == b"Stood for a shift"));
    let form = app
        .easy_form(None, "New after action review", false)
        .unwrap();
    assert!(
        form.fields().iter().any(|f| f.is_date()),
        "the date has a calendar"
    );
    for (title, received) in [
        ("A", "2026-09-10"),
        ("B", "2026-09-20"),
        ("C", "2026-12-01"),
    ] {
        run_ok(
            &mut app,
            &format!("add-claim {title} --customer=Acme --received={received}"),
        );
    }
    let chart = app.page("claims", None).unwrap().charts.remove(0);
    assert_eq!(chart.labels, ["2026-09", "2026-10", "2026-11", "2026-12"]);
    assert_eq!(chart.points, [2.0, 2.0, 2.0, 3.0]);
}

#[test]
fn a_tool_is_validated_before_production_and_the_record_is_printed() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"add-record tool-validation "Mould M-12" --date=2026-12-09 --reason=after_repair --result=released_with_conditions --findings="Flash on one edge""#,
    );
    assert_ne!(
        run_line(
            &mut app,
            r#"add-record tool-validation M --date=2026-12-09 --reason=new_tool"#
        )
        .exit_code,
        0,
        "a result is needed"
    );
    let page = app.page("toolvalidation", None).unwrap();
    assert_eq!(page.tables[0].rows.len(), 1);
    let id = page.tables[0].rows[0].id.clone();
    let (_, paper) = app.report("record", &id, None).unwrap();
    assert!(paper.windows(17).any(|w| w == b"Flash on one edge"));
    let form = app.easy_form(None, "New tool validation", false).unwrap();
    assert_eq!(form.fields().iter().filter(|f| f.is_date()).count(), 2);
}

#[test]
fn a_tolerance_table_is_imported_and_a_requirement_takes_its_limits_from_it() {
    let directory = std::env::temp_dir().join(format!("oeqms-tolerance-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let file = directory.join("own.csv");
    std::fs::write(
        &file,
        "table;over;up to;plus;minus\nOwn A;0;4;0,2;\nOwn A;4;10;0,25;0,1\nOwn A;3;5;9;\n",
    )
    .unwrap();
    let journal = crate::journal::Journal::at(directory.join("state.journal"));
    let mut app = DemoApp::new();
    let said = crate::session::run_recorded(
        &mut app,
        &journal,
        &[
            "import-tolerances".to_owned(),
            file.to_string_lossy().into_owned(),
        ],
    );
    // The third line overlaps the first two and is refused.
    assert!(
        said.output.stdout.contains("2 of 3 entries"),
        "{} {}",
        said.output.stdout,
        said.output.stderr
    );
    let created = |said: String| {
        said.split_whitespace()
            .nth(2)
            .unwrap()
            .trim_end_matches(':')
            .to_owned()
    };
    run_ok(&mut app, "define-level System 1");
    let seal = created(run_ok(&mut app, r#"add-subject "Seal" System"#));
    let wall = created(run_ok(
        &mut app,
        r#"define-characteristic "Wall" --kind=product --value-space=quantitative --unit=mm --domain=dimensional"#,
    ));
    assert_eq!(
        app.page("tolerances", None).unwrap().tables[0].rows.len(),
        2
    );
    let said = run_ok(
        &mut app,
        &format!(r#"assign-characteristic {wall} {seal} --requirement="4,4 own a""#),
    );
    assert!(said.contains("limits 4.3 to 4.65"), "{said}");
    assert!(run_line(
        &mut app,
        &format!(
            r#"assign-characteristic {wall} {seal} --role=controlled --requirement="40 Own A""#
        )
    )
    .stderr
    .contains("no range for the size 40"));
    std::fs::remove_dir_all(&directory).unwrap();
}

#[test]
fn a_verdict_is_never_preselected() {
    let mut app = DemoApp::new();
    let form = app.easy_form(None, "New tool validation", false).unwrap();
    let result = form
        .fields()
        .into_iter()
        .find(|field| field.label == "Result")
        .unwrap()
        .clone();
    assert_eq!(result.default, "");
    let html = crate::view_model::render_form_html(&form, "/x", &[], None, "/");
    assert!(
        html.contains("<option value=\"\">(choose)</option>"),
        "{html}"
    );
}

#[test]
fn a_table_is_picked_in_the_form_and_a_value_outside_it_is_told() {
    let mut app = DemoApp::new();
    let created = |said: String| {
        said.split_whitespace()
            .nth(2)
            .unwrap()
            .trim_end_matches(':')
            .to_owned()
    };
    run_ok(&mut app, "define-level System 1");
    let seal = created(run_ok(&mut app, r#"add-subject "Seal" System"#));
    let wall = created(run_ok(
        &mut app,
        r#"define-characteristic "Wall" --kind=product --value-space=quantitative --unit=mm --domain=dimensional"#,
    ));
    let asks_table = |app: &mut DemoApp| {
        let card = app.object_card_at(&seal, None).unwrap();
        card.actions
            .iter()
            .find(|form| form.verb == "assign-characteristic")
            .unwrap()
            .fields()
            .iter()
            .any(|field| field.label.starts_with("Tolerance table"))
    };
    assert!(!asks_table(&mut app), "there is no table yet");
    run_ok(
        &mut app,
        r#"add-record tolerance "Own A" --over=0 --upto=10 --plus=0,25"#,
    );
    assert!(asks_table(&mut app));
    let listed = format!("{:?}", app.page("tolerances", None).unwrap().tables);
    assert!(listed.contains("0.25"), "decimals are shown: {listed}");
    let said = run_ok(
        &mut app,
        &format!(r#"assign-characteristic {wall} {seal} --requirement=4,4 --table="Own A""#),
    );
    assert!(said.contains("limits 4.15 to 4.65"), "{said}");
    let assignment = created(said);
    let record = |app: &mut DemoApp, value: &str| {
        run_ok(
            app,
            &format!("record-value {assignment} {value} --basis=measured --reference=caliper"),
        )
    };
    assert!(record(&mut app, "4,65").contains("; within 4.4 +/- 0.25"));
    let attention = |app: &mut DemoApp| {
        let page = app.page("home", None).unwrap();
        format!("{:?}", page.tables)
    };
    assert!(!attention(&mut app).contains("is outside the requirement"));
    assert!(record(&mut app, "4,7").contains("OUTSIDE the requirement"));
    assert!(attention(&mut app).contains("value 4.7 is outside the requirement"));
}

#[test]
fn the_graph_shows_a_record_with_what_it_is_connected_to_and_predictions_say_where_values_head() {
    let mut app = DemoApp::new();
    let created = |said: String| {
        said.split_whitespace()
            .nth(2)
            .unwrap()
            .trim_end_matches(':')
            .to_owned()
    };
    run_ok(&mut app, "define-level System 1");
    let line = created(run_ok(&mut app, r#"add-subject "Line" System"#));
    let temperature = created(run_ok(
        &mut app,
        r#"define-characteristic "Temperature" --kind=process --value-space=quantitative --unit=C --domain=thermal"#,
    ));
    let assignment = created(run_ok(
        &mut app,
        &format!(r#"assign-characteristic {temperature} {line} --requirement="20-30 C""#),
    ));
    let empty = app.page("predictions", None).unwrap();
    assert!(empty.charts.is_empty() && !empty.findings.is_empty());
    for step in 0..12 {
        let value = 22.0 + f64::from(step) * 0.5;
        run_ok(
            &mut app,
            &format!("record-value {assignment} {value} --basis=measured --reference=probe"),
        );
    }

    let page = app.page("predictions", Some(&assignment)).unwrap();
    let chart = &page.charts[0];
    assert_eq!((chart.points.len(), chart.forecast.len()), (12, 5));
    assert!((chart.forecast[0].value - 28.0).abs() < 1e-9);
    // 28, 28.5 ... 30 are inside: the sixth value ahead is beyond the limit.
    assert!(
        format!("{:?}", page.tables[0].rows).contains("upper limit in about 6"),
        "{:?}",
        page.tables[0].rows
    );
    assert!(app.page("predictions", Some("q-9999")).is_err());

    let graph = app.page("graph", Some(&line)).unwrap();
    let drawn = graph.charts[0].graph.clone().unwrap();
    assert_eq!(drawn.nodes[0].id, line);
    let column = |id: &str| {
        drawn
            .nodes
            .iter()
            .find(|node| node.id == id)
            .unwrap()
            .column
    };
    assert_eq!((column(&assignment), column(&temperature)), (1, 2));
    let index = |id: &str| drawn.nodes.iter().position(|node| node.id == id).unwrap();
    for other in [&line, &temperature] {
        let edge = (index(&assignment), index(other));
        assert!(drawn.edges.contains(&edge), "{:?}", drawn.edges);
    }
    // Without a selection the centre is an assignment, and it offers its prediction.
    let around = app.page("graph", None).unwrap();
    assert_eq!(around.tables[0].rows[0].id, assignment);
    assert_eq!(
        around.actions[0].command,
        format!("page predictions --select={assignment}")
    );
    assert!(app.page("graph", Some("q-9999")).is_err());
    // The reports carry the charts: the dashed expectation and the boxes of the graph.
    let pdf = |app: &mut DemoApp, page: &str, select: &str| {
        let bytes = app.report("page", page, Some(select)).unwrap().1;
        String::from_utf8_lossy(&bytes).into_owned()
    };
    let predicted = pdf(&mut app, "predictions", &assignment);
    assert!(predicted.contains("[4 3] 0 d") && predicted.contains("expected next"));
    let drawn_graph = pdf(&mut app, "graph", &line);
    assert!(
        drawn_graph.contains(&format!("({line} subject)")),
        "a box of the graph"
    );
}

#[test]
fn breakdowns_with_dates_say_when_the_next_is_to_be_expected() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#,
    );
    let stop = |app: &mut DemoApp, rest: &str| {
        run_ok(
            app,
            &format!("report-downtime asset-0001 30 --reason=breakdown{rest}"),
        )
    };
    stop(&mut app, "");
    let page = app.page("predictions", None).unwrap();
    assert_eq!(page.tables.len(), 1);
    assert!(format!("{:?}", page.findings).contains("1 reported without a date"));
    let refused = run_rejected(
        &mut app,
        "report-downtime asset-0001 30 --reason=breakdown --date=2026-02-30",
    );
    assert!(refused.contains("YYYY-MM-DD"), "{refused}");
    for date in ["2026-11-01", "2026-11-11", "2026-12-01"] {
        stop(&mut app, &format!(" --date={date}"));
    }
    // A planned stop says nothing about when the machine will break.
    run_ok(
        &mut app,
        "report-downtime asset-0001 30 --reason=planned_stop --date=2026-12-02",
    );
    // The machine picked in the window is no error.
    let page = app.page("predictions", Some("asset-0001")).unwrap();
    let cells = page.tables[1].rows[0]
        .cells
        .iter()
        .map(|cell| cell.plain().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(
        cells[1..],
        [
            "Press P-1",
            "3",
            "15",
            "2026-12-01",
            "2026-12-16",
            "2026-12-11 to 2026-12-21"
        ]
    );
}

#[test]
fn a_day_that_does_not_exist_is_refused_when_entered_and_still_replays_from_an_old_journal() {
    let path = std::env::temp_dir().join(format!("oeqms-dates-{}", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let journal = crate::journal::Journal::at(path.clone());
    let args = |line: &str| cli::split_command_line(line).unwrap();
    let wrong = args("add-validation-test Shock --due=2027-02-30");

    let mut app = DemoApp::new();
    let refused = crate::session::run_recorded(&mut app, &journal, &wrong);
    assert_eq!(refused.output.exit_code, 1);
    assert!(refused.output.stderr.contains("no day 2027-02-30"));
    assert!(journal.load().unwrap().is_empty(), "nothing is recorded");

    // A journal from before the check holds such a line.
    journal.append(&wrong).unwrap();
    let mut replayed = DemoApp::new();
    crate::session::replay_journal(&mut replayed, &journal).unwrap();
    let page = replayed.page("validation", None).unwrap();
    assert_eq!(page.tables[0].rows.len(), 1);
    let _ = std::fs::remove_file(&path);
}

/// One record of every register of the menu, entered through its own form, in the order of the
/// registers (what refers to another comes after it).
fn with_a_record_of_every_menu_register() -> (DemoApp, Vec<String>) {
    use crate::view_model::{FieldArg, FieldKind, FormArg};
    let mut app = DemoApp::new();
    let mut lines = Vec::new();
    for register in crate::registers_menu::MENU_REGISTERS {
        let form = app
            .easy_form(None, register.new_label, false)
            .unwrap_or_else(|error| panic!("{}: {error}", register.new_label));
        assert_eq!(
            (form.verb.as_str(), form.args.first()),
            (
                "add-record",
                Some(&FormArg::Fixed(register.slug.to_owned()))
            ),
            "{} is the name of another button too",
            register.new_label
        );
        let mut line = format!("{} {}", form.verb, register.slug);
        for arg in &form.args {
            let FormArg::Field(field) = arg else { continue };
            let item = register
                .fields
                .iter()
                .find(|item| matches!(field.arg, FieldArg::Option(name) if name == item.name));
            let value = match &field.kind {
                FieldKind::Choice(values) => values
                    .iter()
                    .map(|(value, _)| value.clone())
                    .find(|value| !value.is_empty())
                    .unwrap_or_default(),
                // What is classified is a record that is here.
                _ if item.is_none() && register.slug == "classification" => {
                    app.page("layouts", None).unwrap().first_row().unwrap()
                }
                _ if item.is_none() => format!("The {}", register.singular),
                _ if field.label.contains("YYYY-MM-DD") => "2026-03-01".to_owned(),
                // A component of an uncertainty has a value unless a study gives it.
                _ if field.required || field.label.starts_with("Value (") => "2".to_owned(),
                _ => continue,
            };
            match field.arg {
                FieldArg::Positional => line.push_str(&format!(" \"{value}\"")),
                FieldArg::Option(name) => line.push_str(&format!(" \"--{name}={value}\"")),
            }
        }
        run_ok(&mut app, &line);
        lines.push(line);
    }
    (app, lines)
}

#[test]
fn every_register_of_the_menu_takes_a_record_and_shows_it_on_its_page() {
    let (mut app, lines) = with_a_record_of_every_menu_register();
    assert_eq!(lines.len(), crate::registers_menu::MENU_REGISTERS.len());
    for register in crate::registers_menu::MENU_REGISTERS {
        let page = app.page(register.page, None).unwrap();
        assert_eq!(page.title, register.title);
        assert_eq!(page.tables[0].rows.len(), 1, "{}", register.slug);
        assert!(page.detail.is_some(), "{}", register.slug);
        let id = page.tables[0].rows[0].id.clone();
        if let Some(last) = register.statuses.last() {
            if register.statuses.len() > 1 {
                run_ok(&mut app, &format!("set-record-status {id} {last}"));
            }
        }
    }
    // Every entry of the menu shows, with data in it.
    for id in crate::view_model::AVAILABLE_PAGES {
        app.page(id, None)
            .unwrap_or_else(|error| panic!("{id}: {error}"));
    }
}

#[test]
fn every_page_of_the_menu_makes_a_pdf_report_and_goes_into_the_html_file() {
    let (mut app, _) = with_a_record_of_every_menu_register();
    let (html, _) = app.export_html().unwrap();
    let mut widest = (0, String::new());
    for id in crate::view_model::AVAILABLE_PAGES {
        let page = app.page(id, None).unwrap();
        // The page as it opens, and with its first record picked.
        for select in [None, page.first_row()] {
            let (name, bytes) = app
                .report("page", id, select.as_deref())
                .unwrap_or_else(|error| panic!("{id}: {error}"));
            assert!(
                name.ends_with(".pdf")
                    && bytes.starts_with(b"%PDF-1.4")
                    && bytes.ends_with(b"%%EOF\n"),
                "{id}: {name}"
            );
        }
        // A page with a wide table is printed on its side.
        let (_, bytes) = app.report("page", id, None).unwrap();
        let wide = page.tables.iter().any(|table| table.columns.len() >= 9);
        let sideways = bytes
            .windows(b"/MediaBox [0 0 842 595]".len())
            .any(|window| window == b"/MediaBox [0 0 842 595]");
        assert_eq!(wide, sideways, "{id}");
        assert!(
            html.contains(&format!("id=\"p-{id}\"")),
            "the HTML file has no page {id}"
        );
        let columns = page.tables.iter().map(|table| table.columns.len()).max();
        if columns.unwrap_or(0) > widest.0 {
            widest = (columns.unwrap_or(0), id.to_owned());
        }
    }
    // A development aid: look at the report of the widest table.
    if let Ok(folder) = std::env::var("OPEN_EQMS_PDF_DIR") {
        let (columns, id) = widest;
        println!("widest table: {columns} columns on {id}");
        let (name, bytes) = app.report("page", &id, None).unwrap();
        std::fs::write(std::path::Path::new(&folder).join(name), bytes).unwrap();
    }
}

#[test]
fn an_entry_is_not_glued_to_a_line_that_was_never_finished() {
    let path = std::env::temp_dir().join(format!(
        "open-eqms-unfinished-{}.journal",
        std::process::id()
    ));
    std::fs::write(&path, "define-level\tSystem\t1").unwrap();
    let journal = crate::journal::Journal::at(path.clone());
    let mut app = DemoApp::new();
    crate::session::replay_journal(&mut app, &journal).unwrap();
    for line in ["define-level Part 2", "define-level Step 3"] {
        let (said, ok) = crate::session::run_line(&mut app, &journal, line);
        assert!(ok, "{said}");
    }
    let text = std::fs::read_to_string(&path).unwrap().replace('\r', "");
    let commands: Vec<&str> = text
        .lines()
        .filter(|line| !line.starts_with("@time\t"))
        .collect();
    assert_eq!(
        commands,
        [
            "define-level\tSystem\t1",
            "define-level\tPart\t2",
            "define-level\tStep\t3"
        ]
    );
    assert!(text.ends_with('\n'));
    assert!(journal.ensure_current().is_ok());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn nothing_is_done_that_could_not_be_saved() {
    let path =
        std::env::temp_dir().join(format!("open-eqms-readonly-{}.journal", std::process::id()));
    std::fs::write(&path, "").unwrap();
    let mut read_only = std::fs::metadata(&path).unwrap().permissions();
    read_only.set_readonly(true);
    std::fs::set_permissions(&path, read_only.clone()).unwrap();

    let journal = crate::journal::Journal::at(path.clone());
    let mut app = DemoApp::new();
    crate::session::replay_journal(&mut app, &journal).unwrap();
    let (said, ok) = crate::session::run_line(&mut app, &journal, "define-level System 1");
    assert!(!ok && said.contains("cannot be saved"), "{said}");
    // Not even in memory: what the screen shows is what the file holds.
    assert_eq!(app.history_last_position(), 0);

    #[allow(clippy::permissions_set_readonly_false)]
    read_only.set_readonly(false);
    std::fs::set_permissions(&path, read_only).unwrap();
    let (said, ok) = crate::session::run_line(&mut app, &journal, "define-level System 1");
    assert!(ok, "{said}");
    let _ = std::fs::remove_file(&path);

    // Looking whether it can be written does not make the file.
    let absent = crate::journal::Journal::at(path.clone());
    absent.check_writable().unwrap();
    assert!(!path.exists() && absent.full_path().is_absolute());
}

#[test]
fn a_new_user_can_begin_from_an_empty_application() {
    let mut app = DemoApp::new();
    let home = app.easy_area_sheet("home", None).unwrap();
    assert!(
        home.hint.starts_with("Nothing is recorded yet"),
        "{}",
        home.hint
    );
    let button = |app: &mut DemoApp, area: &str, label: &str| {
        let sheet = app.easy_area_sheet(area, None).unwrap();
        let found = sheet.buttons.into_iter().find(|b| b.label == label);
        found
            .unwrap_or_else(|| panic!("{area} has no {label}"))
            .form
    };
    // Nothing can be said about a machine, or measured, before there is something.
    assert!(button(&mut app, "operations", "Report downtime").is_none());
    assert!(button(&mut app, "spc", "Record value").is_none());
    let form = button(&mut app, "operations", "New machine").expect("a form");
    assert_eq!(form.verb, "add-equipment");

    run_ok(&mut app, r#"add-equipment "Press 1" --location=Hall"#);
    run_ok(
        &mut app,
        r#"add-equipment Gauge --class=measuring_equipment --calibration-every=365 --calibration-due=2027-01-31"#,
    );
    assert!(run_rejected(&mut app, "add-equipment Other --calibration-every=30").contains("both"));
    let shown = run_ok(&mut app, "show-asset asset-0001");
    assert!(
        !shown.contains("Demo Instruments") && !shown.contains("SN-100"),
        "nothing is made up: {shown}"
    );
    assert!(run_rejected(&mut app, r#"add-equipment "press 1""#).contains("already registered"));
    assert!(button(&mut app, "operations", "Report downtime").is_some());
    let home = app.easy_area_sheet("home", None).unwrap();
    assert!(
        home.hint.starts_with("What needs attention"),
        "{}",
        home.hint
    );

    let made = |app: &mut DemoApp, line: &str| {
        let said = run_ok(app, line);
        said[said.find("q-").unwrap()..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect::<String>()
    };
    let length = made(
        &mut app,
        r#"define-characteristic "Length" --kind=product --value-space=quantitative --unit=mm"#,
    );
    run_ok(&mut app, "define-level Part 1");
    let cover = made(&mut app, "add-subject Cover Part");
    let line = format!(r#"assign-characteristic {length} {cover} --requirement="9-11 mm""#);
    let assignment = made(&mut app, &line);
    let first = button(&mut app, "spc", "Record value").expect("a form");
    assert_eq!(first.verb, "record-value");
    run_ok(
        &mut app,
        &format!("record-value {assignment} 10 --basis=measured --reference=caliper"),
    );
}

#[test]
fn records_past_number_9999_stay_in_the_order_they_were_made() {
    use std::cmp::Ordering;
    assert_eq!(crate::ids::in_order("q-9999", "q-10000"), Ordering::Less);
    assert_eq!(crate::ids::in_order("q-10000", "q-100000"), Ordering::Less);
    assert_eq!(crate::ids::in_order("q-0002", "q-0010"), Ordering::Less);
    assert_eq!(crate::ids::in_order("asset-0002", "q-0001"), Ordering::Less);
    assert_eq!(crate::ids::in_order("q-0001", "q-0001"), Ordering::Equal);

    let mut app = DemoApp::new();
    app.number_records_from(9998);
    for line in [
        r#"add-record supplier "First""#,
        r#"add-record supplier "Second""#,
        r#"add-record supplier "Third""#,
        "set-kpi-target actions-validated 80",
    ] {
        run_ok(&mut app, line);
    }
    let page = app.page("suppliers", None).unwrap();
    let ids = page.tables[0]
        .rows
        .iter()
        .map(|row| row.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(ids, ["q-9998", "q-9999", "q-10000"]);
    // The newest target of a KPI is the one that holds, also across the fifth digit.
    for target in ["70", "60"] {
        run_ok(
            &mut app,
            &format!("set-kpi-target actions-validated {target}"),
        );
    }
    let page = app.page("kpi", Some("actions-validated")).unwrap();
    let shown = format!("{:?}", page.detail);
    assert!(shown.contains("60"), "{shown}");
}

#[test]
fn picking_a_row_of_any_table_shows_the_page_and_not_an_error() {
    let (mut registers, _) = with_a_record_of_every_menu_register();
    let mut quality = DemoApp::new();
    for line in QUALITY_SCENARIO.lines() {
        run_ok(&mut quality, line);
    }
    let (mut picked, mut refused) = (0, std::collections::BTreeSet::new());
    for app in [&mut quality, &mut registers] {
        for id in crate::view_model::AVAILABLE_PAGES {
            let Ok(page) = app.page(id, None) else {
                continue;
            };
            for table in &page.tables {
                let Some(row) = table.rows.first() else {
                    continue;
                };
                // A row without an identity is not offered to be picked.
                if row.id.is_empty() {
                    continue;
                }
                picked += 1;
                // What the window does with the click: a row that names a page opens it, a
                // menu area opens the area, any other row is picked on the same page.
                let link = row
                    .cells
                    .iter()
                    .find_map(|cell| crate::actions::page_link(&cell.plain()));
                let (target, select) = match link {
                    Some((page, select)) => (page, select),
                    None => match crate::view_model::area_page(&row.id) {
                        Some(page) => (page, None),
                        None => (id.to_owned(), Some(row.id.clone())),
                    },
                };
                if let Err(error) = app.page(&target, select.as_deref()) {
                    refused.insert(format!("{id} / {} / {}: {error}", table.title, row.id));
                }
            }
        }
    }
    assert!(picked > 100, "only {picked} rows were picked");
    assert!(refused.is_empty(), "{refused:#?}");
}

#[test]
fn the_overviews_of_the_menu_add_up_what_the_records_say() {
    let mut app = DemoApp::new();
    for line in [
        "add-record budget Tools --period=2026 --budgeted=100 --actual=140",
        "add-record cost-entry Scrapped --amount=30 --category=internal_failure",
        "add-record cost-entry Checks --amount=10 --category=appraisal",
        "add-record spare-part Seal --on_hand=1 --minimum=4",
        "add-record employee Ana --shift=A",
        "add-record employee Bor --shift=B",
        "add-record skill Ana --skill=Setting --level=4",
        "add-record skill Bor --skill=Setting --level=1",
        "add-record role \"Shift leader\"",
    ] {
        run_ok(&mut app, line);
    }
    let finance = app.page("finance", None).unwrap();
    assert_eq!(finance.kpis[0].value, "100");
    assert_eq!(finance.kpis[1].value, "140");
    assert_eq!(finance.findings[0].items.len(), 1);

    let quality = app.page("costofquality", None).unwrap();
    assert_eq!(quality.kpis[0].value, "30");
    assert_eq!(quality.kpis[1].value, "10");

    let care = app.page("productionmaintenance", None).unwrap();
    assert_eq!(care.findings[0].items.len(), 1);
    assert_eq!(
        app.page("servicebom", None).unwrap().findings[0]
            .items
            .len(),
        1
    );

    // Setting: one can do it alone, in shift A; shift B has nobody.
    let cover = app.page("coveragematrix", None).unwrap();
    let row = &cover.tables[0].rows[0];
    let cells = row
        .cells
        .iter()
        .map(|cell| cell.plain())
        .collect::<Vec<_>>();
    assert_eq!(cells, ["Setting", "1", "0", "1", "1"]);
    assert_eq!(cover.kpis[1].value, "1");
    assert_eq!(cover.kpis[2].value, "1");

    let matrix = app.page("qualificationmatrix", None).unwrap();
    assert_eq!(matrix.tables[0].rows.len(), 2);
}

#[test]
fn a_record_of_a_register_is_found_and_opens_its_workspace() {
    let mut app = DemoApp::new();
    run_ok(&mut app, "add-record supplier \"Alpha Plastics\"");
    let found = app.workspace_search("Alpha Plastics", None).unwrap();
    assert_eq!(found.tables[0].rows.len(), 1);
    assert_eq!(found.tables[0].rows[0].cells[1].plain(), "supplier");
    let id = found.tables[0].rows[0].id.clone();
    let workspace = app.object_workspace(&id, None, None).unwrap();
    assert!(
        workspace.title.contains("Alpha Plastics"),
        "{}",
        workspace.title
    );
}

#[test]
fn a_lot_past_its_expiry_is_not_used_without_a_reason_and_does_not_go_first() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        "receive-lot Resin --lot=A --date=2026-01-10 --quantity=10 --expires=2026-03-31",
    );
    run_ok(
        &mut app,
        "receive-lot Resin --lot=B --date=2026-02-10 --quantity=10 --expires=2026-12-31",
    );
    run_rejected(
        &mut app,
        "receive-lot Resin --lot=C --date=2026-02-10 --quantity=1 --expires=2026-01-01",
    );
    // In March the older lot still goes first; in April it has expired and does not.
    run_rejected(&mut app, "issue-lot q-0002 1 --date=2026-03-01");
    run_ok(&mut app, "issue-lot q-0002 1 --date=2026-04-02");
    let refused = run_rejected(&mut app, "issue-lot q-0001 1 --date=2026-04-02");
    assert!(refused.contains("expired on 2026-03-31"), "{refused}");
    let said = run_ok(
        &mut app,
        "issue-lot q-0001 1 --date=2026-04-02 \"--reason=retested\"",
    );
    assert!(said.contains("had expired"), "{said}");
    let page = app.page("inventory", None).unwrap();
    assert!(
        page.findings
            .iter()
            .any(|finding| finding.items == ["Resin lot A, expired 2026-03-31"]),
        "{:?}",
        page.findings
    );
}

/// A development aid: how long commands and pages take once a plant's worth of records is in.
/// `cargo test --release -p open-eqms-demo how_long_with_many_records -- --ignored --nocapture`
#[test]
#[ignore = "measures; read what it prints"]
fn how_long_with_many_records() {
    use std::time::Instant;
    let run = |app: &mut DemoApp, line: &str| {
        let args = crate::cli::split_command_line(line).unwrap();
        let output = crate::cli::run_command(app, &args);
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
    };
    let mut app = DemoApp::new();
    run(&mut app, "define-level Line 1");
    run(&mut app, r#"add-subject "Plant" Line"#);
    let mut done = 0usize;
    for size in [250usize, 1000, 2000] {
        let started = Instant::now();
        let added = size - done;
        for index in done..size {
            run(
                &mut app,
                &format!(r#"add-record supplier "Supplier {index}""#),
            );
        }
        done = size;
        println!(
            "{size} records: {:.2} ms per command over the last {added}",
            started.elapsed().as_secs_f64() * 1000.0 / added as f64
        );
        let mut slow = Vec::new();
        for id in crate::view_model::AVAILABLE_PAGES {
            let started = Instant::now();
            let _ = app.page(id, None);
            slow.push((started.elapsed().as_secs_f64() * 1000.0, id));
        }
        slow.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (taken, id) in slow.iter().take(6) {
            println!("  page {id}: {taken:.1} ms");
        }
    }
    // The other things a plant records often.
    let many = |app: &mut DemoApp, what: &str, count: usize, line: &dyn Fn(usize) -> String| {
        let mut last = 0.0;
        for step in 0..4 {
            let started = Instant::now();
            for index in 0..count {
                run(app, &line(step * count + index));
            }
            last = started.elapsed().as_secs_f64() * 1000.0 / count as f64;
        }
        println!("{what}: {last:.2} ms per command near {}", 4 * count);
    };
    run(&mut app, "define-level Step 2");
    run(&mut app, r#"add-subject "Quench step" Step"#);
    run(
        &mut app,
        r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#,
    );
    // The identity the last command made.
    let made = |app: &mut DemoApp, line: &str| {
        let args = crate::cli::split_command_line(line).unwrap();
        let output = crate::cli::run_command(app, &args);
        assert_eq!(output.exit_code, 0, "{line}: {}", output.stderr);
        let at = output.stdout.find("q-").unwrap();
        output.stdout[at..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect::<String>()
    };
    let characteristic = made(
        &mut app,
        r#"define-characteristic "Temperature" --kind=process --value-space=quantitative --unit=C"#,
    );
    let subject = made(&mut app, r#"add-subject "Mould" Step"#);
    let assignment = made(
        &mut app,
        &format!(r#"assign-characteristic {characteristic} {subject} --requirement="20-30 C""#),
    );
    many(&mut app, "report-downtime", 250, &|_| {
        "report-downtime asset-0001 5 --reason=breakdown --date=2026-11-01".to_owned()
    });
    many(&mut app, "add-requirement", 250, &|index| {
        format!(r#"add-requirement "Requirement {index}""#)
    });
    many(&mut app, "easy-risk", 100, &|index| {
        format!(
            r#"easy-risk {assignment} "Mode {index}" "Cause {index}" --effect="Scrap" --severity=7 --occurrence=2 --detection=5"#
        )
    });
}

/// A development aid: how long the application takes to start on a long journal.
/// `cargo test --release -p open-eqms-demo how_long_to_start -- --ignored --nocapture`
#[test]
#[ignore = "measures; read what it prints"]
fn how_long_to_start() {
    use std::time::Instant;
    for size in [1000usize, 4000] {
        let path = std::env::temp_dir().join(format!(
            "open-eqms-start-{}-{size}.journal",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let journal = crate::journal::Journal::at(path.clone());
        let mut app = DemoApp::new();
        let started = Instant::now();
        for index in 0..size {
            // A plant's mix: registers, requirements and stops of a machine.
            let line = match index % 4 {
                _ if index == 0 => {
                    r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#
                        .to_owned()
                }
                0 => format!(r#"add-record supplier "Supplier {index}""#),
                1 => format!(r#"add-requirement "Requirement {index}""#),
                2 => format!(r#"add-record budget "Budget {index}" --period=2026"#),
                _ => "report-downtime asset-0001 5 --reason=breakdown --date=2026-11-01".to_owned(),
            };
            let (said, ok) = crate::session::run_line(&mut app, &journal, &line);
            assert!(ok, "{line}: {said}");
        }
        let recorded = started.elapsed();
        let started = Instant::now();
        let mut again = DemoApp::new();
        crate::session::replay_journal(&mut again, &crate::journal::Journal::at(path.clone()))
            .unwrap();
        println!(
            "{size} commands: recorded in {recorded:.2?}, started again in {:.2?}",
            started.elapsed()
        );
        assert_eq!(app.history_last_position(), again.history_last_position());
        let _ = std::fs::remove_file(&path);
    }
}

#[test]
fn a_prospect_becomes_a_customer_and_is_counted_on_its_page() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"add-record prospect "Acme Tools" --country=SI --contact="Ana Novak" --source=fair --next=2027-02-01"#,
    );
    run_ok(
        &mut app,
        r#"add-record prospect "Beta Metals" --source=referral"#,
    );
    // A company is entered once.
    assert!(run_rejected(&mut app, r#"add-record prospect "acme tools""#).contains("already"));
    run_ok(&mut app, "set-record-status q-0001 contacted");

    let page = app.page("prospects", None).unwrap();
    assert_eq!(page.title, "Prospects (potential customers)");
    let labels = page
        .actions
        .iter()
        .map(|a| a.label.as_str())
        .collect::<Vec<_>>();
    assert!(labels.contains(&"New prospect") && labels.contains(&"Make a customer"));

    // It becomes a customer with the code given; what was known is taken over.
    assert!(run_rejected(&mut app, "convert-prospect q-0001").contains("--code"));
    assert!(run_rejected(&mut app, "convert-prospect q-9999 --code=A1").contains("not a prospect"));
    run_ok(&mut app, "convert-prospect q-0001 --code=A1");
    let customers = app.page("customers", None).unwrap();
    let text = format!("{:?}", customers.tables);
    assert!(
        text.contains("Acme Tools") && text.contains("Ana Novak"),
        "{text}"
    );
    assert!(run_rejected(&mut app, "convert-prospect q-0001 --code=A2").contains("already"));
    // The code of a customer is not given twice.
    assert!(run_rejected(&mut app, "convert-prospect q-0002 --code=A1").contains("belongs"));
    let shown = app.page("prospects", Some("q-0001")).unwrap();
    assert!(format!("{:?}", shown.detail).contains("converted"));

    // The form offers the prospects that can still be converted, the first picked one preset.
    let form = app
        .registers_form(None, "New prospect")
        .unwrap()
        .expect("a form");
    assert_eq!(form.verb, "add-record");
}

#[test]
fn the_sales_overview_counts_prospects_leads_and_quotations_from_their_records() {
    let mut app = DemoApp::new();
    let empty = app.page("salesoverview", None).unwrap();
    assert!(empty.charts.is_empty(), "nothing to draw yet");
    let kpi = |page: &crate::view_model::Page, label: &str| {
        page.kpis
            .iter()
            .find(|kpi| kpi.label == label)
            .unwrap_or_else(|| panic!("no {label}"))
            .clone()
    };
    assert_eq!(kpi(&empty, "Share won").value, "-");

    run_ok(&mut app, r#"add-record prospect "Acme Tools""#);
    run_ok(
        &mut app,
        r#"add-record lead "Line for Acme" --customer="Acme Tools" --value=1000 --owner=Ana"#,
    );
    run_ok(&mut app, r#"add-record lead "Spare parts" --value=500"#);
    run_ok(
        &mut app,
        r#"add-record lead "Old offer" --value=200 --owner=Ana"#,
    );
    run_ok(&mut app, "set-record-status q-0002 won");
    run_ok(&mut app, "set-record-status q-0004 lost");
    run_ok(
        &mut app,
        r#"add-record quotation "RFQ 1" --customer="Acme Tools" --price=900"#,
    );

    let page = app.page("salesoverview", None).unwrap();
    assert_eq!(kpi(&page, "Prospects").value, "1");
    // Open: the one lead that is not decided; won and lost are one each.
    assert_eq!(kpi(&page, "Open leads").value, "1");
    assert_eq!(kpi(&page, "Won").value, "1");
    assert_eq!(kpi(&page, "Share won").value, "50%");
    assert_eq!(kpi(&page, "Quotations open").value, "1");
    let chart = &page.charts[0];
    assert_eq!(chart.labels.len(), 5);
    assert_eq!(chart.bars[0].values.iter().sum::<f64>(), 1700.0);
    let named = |title: &str| {
        page.findings
            .iter()
            .any(|finding| finding.title.contains(title))
    };
    assert!(named("no next contact date"));
    assert!(named("nobody responsible"));
    assert!(page.actions.iter().any(|a| a.label == "New prospect"));
}

#[test]
fn the_management_report_has_a_cover_contents_and_a_section_for_each_page() {
    let contains = |bytes: &[u8], text: &str| {
        bytes
            .windows(text.len())
            .any(|window| window == text.as_bytes())
    };
    let pages = |bytes: &[u8]| {
        String::from_utf8_lossy(bytes)
            .matches("/Type /Page ")
            .count()
    };

    // Even with nothing recorded it is a report, not an error.
    let mut empty = DemoApp::new();
    let (name, bytes) = empty.report("management", "", None).unwrap();
    assert_eq!(name, "management-report.pdf");
    assert!(bytes.starts_with(b"%PDF") && contains(&bytes, "Management report"));
    assert!(contains(&bytes, "Nothing recorded yet."));

    // With records: the same records give the same bytes, the contents name their pages and
    // the remarks of the owner come on the cover.
    let (mut app, _) = with_a_record_of_every_menu_register();
    let (_, first) = app
        .report("management", "", Some("Remark of the owner."))
        .unwrap();
    let (_, again) = app
        .report("management", "", Some("Remark of the owner."))
        .unwrap();
    assert_eq!(first, again, "the report holds no date of the day");
    assert!(pages(&first) >= 12, "{} pages", pages(&first));
    for text in [
        "At a glance",
        "Contents",
        "Remark of the owner.",
        "1. Key performance indicators",
        "11. Project risks and issues",
        "6. Sales",
    ] {
        assert!(contains(&first, text), "{text}");
    }
    // The first section begins on the second page: the cover is one page.
    assert!(
        contains(&first, "page 2"),
        "the contents give the page of a section"
    );
    let (_, plain) = app.report("management", "", None).unwrap();
    assert!(!contains(&plain, "Remarks"));

    // The same sections as slides: paper on its side, a title slide and one for each section.
    let (name, slides) = app.report("slides", "", None).unwrap();
    assert_eq!(name, "slides.pdf");
    assert!(contains(&slides, "842.0 595.0") || contains(&slides, "842 595"));
    assert_eq!(pages(&slides), 12, "{} slides", pages(&slides));
    assert!(contains(&slides, "How the business stands") && contains(&slides, "Sales"));

    // The command writes the file, and a wrong kind is told what the kinds are.
    let dir = std::env::temp_dir().join("open-eqms-management-report-test");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("m.pdf");
    let line = format!(
        "report management --notes=\"For the board.\" --file={}",
        file.display()
    );
    run_ok(&mut app, &line);
    assert!(std::fs::read(&file).unwrap().starts_with(b"%PDF"));
    std::fs::remove_dir_all(&dir).ok();
    assert!(app
        .report("nothing", "", None)
        .unwrap_err()
        .contains("management"));
}

#[test]
fn investors_are_followed_and_their_funding_is_counted_on_the_finance_page() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"add-record investor "Angel A" --kind=business_angel --round=Seed --amount=100000 --committed=40000 --next=2027-03-01"#,
    );
    run_ok(
        &mut app,
        r#"add-record investor "Fund B" --kind=venture_fund --amount=250000"#,
    );
    assert!(run_rejected(&mut app, r#"add-record investor "angel a""#).contains("already"));
    run_ok(&mut app, "set-record-status q-0002 interested");
    assert!(run_rejected(&mut app, "set-record-status q-0002 paid").contains("one of"));

    let page = app.page("investors", None).unwrap();
    assert_eq!(page.title, "Investors & funding");
    assert_eq!(page.tables[0].rows.len(), 2);
    let finance = app.page("finance", None).unwrap();
    let card = finance
        .kpis
        .iter()
        .find(|kpi| kpi.label == "Funding committed")
        .expect("a card");
    assert_eq!(
        (card.value.as_str(), card.foot.as_str()),
        ("40000", "of 350000 asked")
    );
    assert!(finance
        .tables
        .iter()
        .any(|table| table.title == "Investors and funding"));
    assert!(finance.actions.iter().any(|a| a.label == "New investor"));
}

#[test]
fn mail_comes_in_from_files_and_is_told_in_the_order_it_happened_without_the_files_on_replay() {
    use crate::journal::Journal;
    let directory = std::env::temp_dir().join(format!("open-eqms-mail-{}", std::process::id()));
    std::fs::create_dir_all(directory.join("mail")).unwrap();
    let mail = |name: &str, date: &str, subject: &str, text: &str| {
        std::fs::write(
            directory.join("mail").join(name),
            format!(
                "From: Ana Novak <ana@example.com>\nTo: owner@example.org\nSubject: {subject}\nDate: {date}\nMessage-ID: <{name}@example.com>\n{}Content-Type: text/plain; charset=utf-8\n\n{text}\n",
                // The answer says which message it answers.
                if name == "b.eml" { "In-Reply-To: <a.eml@example.com>\n" } else { "" }
            ),
        )
        .unwrap();
    };
    // Written out of order on purpose; the second names a record there is not.
    mail(
        "b.eml",
        "Tue, 8 Dec 2026 10:00:00 +0100",
        "Answer",
        "We checked q-0001 and q-0777.",
    );
    mail(
        "a.eml",
        "Mon, 7 Dec 2026 09:15:00 +0100",
        "Claim",
        "The part q-0001 is soft.",
    );
    mail(
        "c.eml",
        "Wed, 9 Dec 2026 08:00:00 +0000",
        "Hello",
        "No record here.",
    );

    let mut app = DemoApp::new();
    let journal = Journal::at(directory.join("state.journal"));
    let run = |app: &mut DemoApp, line: &str| {
        let args = cli::split_command_line(line).unwrap();
        session::run_recorded(app, &journal, &args)
    };
    run(&mut app, r#"add-subject "Cooling line""#);
    let said = run(
        &mut app,
        &format!("import-emails \"{}\"", directory.join("mail").display()),
    );
    assert_eq!(said.output.exit_code, 0, "{}", said.output.stdout);
    assert!(
        said.output.stdout.contains("3 of 3 entries"),
        "{}",
        said.output.stdout
    );
    // The same mail twice does not make two of each.
    let again = run(
        &mut app,
        &format!("import-emails \"{}\"", directory.join("mail").display()),
    );
    assert!(
        again.output.stdout.contains("0 of 3"),
        "{}",
        again.output.stdout
    );

    let page = app.page("communicationtimeline", None).unwrap();
    let order = page.tables[0]
        .rows
        .iter()
        .map(|row| row.cells[5].plain())
        .collect::<Vec<_>>();
    assert_eq!(order.len(), 3);
    assert!(
        order[0].ends_with("Claim") && order[1].ends_with("Answer") && order[2].ends_with("Hello"),
        "{order:?}"
    );
    // The claim and its answer are one conversation; the greeting stands alone.
    let talk = page.tables[0]
        .rows
        .iter()
        .map(|row| row.cells[6].plain())
        .collect::<Vec<_>>();
    assert_eq!(talk, ["#1", "#1", ""]);
    // 09:15 at +0100 is 08:15 UTC.
    assert_eq!(page.tables[0].rows[0].cells[2].plain(), "08:15");
    // What each record was told of: q-0001 twice, and q-0777 is not in this application.
    let told = &page.tables[1].rows;
    assert_eq!(told.len(), 2);
    assert_eq!(told[0].cells[1].plain(), "2");
    assert!(told[1].cells[0].plain().contains("not in this application"));
    assert!(page
        .findings
        .iter()
        .any(|f| f.items.contains(&"q-0777".to_owned())));
    assert_eq!(page.kpis[2].value, "1", "one message names no record");

    // A restart needs no mail file: the journal holds the commands.
    std::fs::remove_dir_all(directory.join("mail")).unwrap();
    let mut restored = DemoApp::new();
    session::replay_journal(&mut restored, &journal).unwrap();
    assert_eq!(
        restored.page("communicationtimeline", None).unwrap().tables[0]
            .rows
            .len(),
        3
    );

    // What cannot be read is told, and nothing is made.
    let wrong = run(&mut app, "import-emails /no/such/place");
    assert_ne!(wrong.output.exit_code, 0);
    std::fs::remove_dir_all(&directory).ok();
}

#[test]
fn documents_of_a_folder_come_onto_the_timeline_and_lists_are_read_from_office_files() {
    use crate::archive::zip_of;
    use crate::journal::Journal;
    let directory = std::env::temp_dir().join(format!("open-eqms-docs-{}", std::process::id()));
    let library = directory.join("library");
    std::fs::create_dir_all(library.join("minutes")).unwrap();
    let core = "<cp:coreProperties><dc:creator>Ana</dc:creator><dcterms:modified>2026-12-01T09:30:00Z</dcterms:modified></cp:coreProperties>";
    let word = zip_of(&[
        (
            "word/document.xml",
            "<w:document><w:p><w:r><w:t>Minutes: q-0001 was rejected.</w:t></w:r></w:p></w:document>",
        ),
        ("docProps/core.xml", core),
    ]);
    std::fs::write(library.join("minutes/meeting.docx"), &word).unwrap();
    std::fs::write(library.join("minutes/~$meeting.docx"), b"lock").unwrap();
    std::fs::write(library.join("broken.pdf"), b"not a pdf").unwrap();
    std::fs::write(library.join("picture.png"), b"png").unwrap();

    let mut app = DemoApp::new();
    let journal = Journal::at(directory.join("state.journal"));
    let run = |app: &mut DemoApp, line: String| {
        let args = cli::split_command_line(&line).unwrap();
        session::run_recorded(app, &journal, &args)
    };
    run(&mut app, r#"add-subject "Cooling line""#.to_owned());
    let said = run(
        &mut app,
        format!("import-documents \"{}\"", library.display()),
    );
    assert_eq!(said.output.exit_code, 0, "{}", said.output.stdout);
    // The lock file and the picture are not documents; the broken one is entered and says why.
    assert!(
        said.output.stdout.contains("2 of 2 entries"),
        "{}",
        said.output.stdout
    );
    let page = app.page("communicationtimeline", None).unwrap();
    let cells = |row: usize| {
        page.tables[0].rows[row]
            .cells
            .iter()
            .map(|cell| cell.plain())
            .collect::<Vec<_>>()
    };
    assert_eq!(cells(0)[1..4], ["2026-12-01", "09:30", "document"]);
    assert_eq!(cells(0)[4], "Ana");
    assert!(cells(0)[5].ends_with("document: minutes/meeting.docx"));
    assert_eq!(cells(0)[7], "q-0001");
    assert!(cells(1)[5].ends_with("document: broken.pdf"));
    // The same folder again brings nothing new.
    let again = run(
        &mut app,
        format!("import-documents \"{}\"", library.display()),
    );
    assert!(
        again.output.stdout.contains("0 of 2"),
        "{}",
        again.output.stdout
    );

    // A list of customers kept in a workbook, below a sheet of something else.
    let sheet = |rows: &str| format!("<worksheet><sheetData>{rows}</sheetData></worksheet>");
    let cell = |text: &str| format!("<c t=\"inlineStr\"><is><t>{text}</t></is></c>");
    let row = |cells: &[&str]| {
        format!(
            "<row>{}</row>",
            cells.iter().map(|c| cell(c)).collect::<String>()
        )
    };
    let other = sheet(&row(&["Notes"]));
    let list = sheet(
        &[
            row(&["Customer name", "Code", "Country"]),
            row(&["Customer-A", "K-1040", "SI"]),
            row(&["Acme; d.o.o.", "K-2", "SI"]),
        ]
        .concat(),
    );
    let book = zip_of(&[
        ("xl/workbook.xml", "<workbook><sheets><sheet name=\"a\" r:id=\"r1\"/><sheet name=\"b\" r:id=\"r2\"/></sheets></workbook>"),
        ("xl/_rels/workbook.xml.rels", "<Relationships><Relationship Id=\"r1\" Target=\"worksheets/sheet1.xml\"/><Relationship Id=\"r2\" Target=\"worksheets/sheet2.xml\"/></Relationships>"),
        ("xl/worksheets/sheet1.xml", &other),
        ("xl/worksheets/sheet2.xml", &list),
    ]);
    let customers = directory.join("customers.xlsx");
    std::fs::write(&customers, book).unwrap();
    let said = run(
        &mut app,
        format!("import-customers \"{}\"", customers.display()),
    );
    assert!(
        said.output.stdout.contains("2 of 2 entries"),
        "{}",
        said.output.stdout
    );
    assert_eq!(app.page("customers", None).unwrap().kpis[0].value, "2");
    // A document without a table is told so.
    let wrong = run(
        &mut app,
        format!(
            "import-customers \"{}\"",
            library.join("minutes/meeting.docx").display()
        ),
    );
    assert_ne!(wrong.output.exit_code, 0);
    let why = format!("{}{}", wrong.output.stdout, wrong.output.stderr);
    assert!(why.contains("no table"), "{why}");
    std::fs::remove_dir_all(&directory).ok();
}

#[test]
fn two_messages_with_one_name_are_both_entered_and_neither_twice() {
    use crate::journal::Journal;
    let directory = std::env::temp_dir().join(format!("open-eqms-twins-{}", std::process::id()));
    std::fs::create_dir_all(directory.join("mail")).unwrap();
    for (file, id, text) in [("a.eml", "one@x", "first"), ("b.eml", "two@x", "second")] {
        std::fs::write(
            directory.join("mail").join(file),
            format!("From: system@x\nSubject: Alarm\nDate: Mon, 7 Dec 2026 09:15:00 +0000\nMessage-ID: <{id}>\n\n{text}\n"),
        )
        .unwrap();
    }
    let mut app = DemoApp::new();
    let journal = Journal::at(directory.join("state.journal"));
    let line = format!("import-emails \"{}\"", directory.join("mail").display());
    let args = cli::split_command_line(&line).unwrap();
    let said = session::run_recorded(&mut app, &journal, &args);
    assert!(
        said.output.stdout.contains("2 of 2 entries"),
        "{}",
        said.output.stdout
    );
    let again = session::run_recorded(&mut app, &journal, &args);
    assert!(
        again.output.stdout.contains("0 of 2"),
        "{}",
        again.output.stdout
    );
    let page = app.page("communicationtimeline", None).unwrap();
    assert_eq!(page.tables[0].rows.len(), 2);
    assert!(page.tables[0].rows[1].cells[5]
        .plain()
        .ends_with("Alarm (2)"));
    let mut restored = DemoApp::new();
    session::replay_journal(&mut restored, &journal).unwrap();
    assert_eq!(
        restored.page("communicationtimeline", None).unwrap().tables[0]
            .rows
            .len(),
        2
    );
    std::fs::remove_dir_all(&directory).ok();
}

#[test]
fn a_record_named_in_an_attached_document_is_named_by_the_message() {
    let text = "Date: Mon, 7 Dec 2026 09:15:00 +0000\nSubject: See attached\nContent-Type: multipart/mixed; boundary=B\n\n--B\nContent-Type: text/plain\n\nPlease see.\n--B\nContent-Type: text/plain; name=\"note.txt\"\nContent-Disposition: attachment; filename=\"note.txt\"\nContent-Transfer-Encoding: base64\n\ncS0wMDQyIGlzIGxhdGU=\n--B--\n";
    let message = crate::email_import::parse(text.as_bytes()).expect("a message");
    assert_eq!(message.attachments, ["note.txt"]);
    assert_eq!(message.about, ["q-0042"]);
    assert!(!message.excerpt.contains("late"));
}

/// What a year of mail costs: `cargo test --release -p open-eqms-demo --lib a_years_mail --
/// --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn a_years_mail_is_taken_in_replayed_and_shown() {
    use crate::journal::Journal;
    use std::time::Instant;
    let count = std::env::var("OPEN_EQMS_COUNT")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(5000);
    let directory = std::env::temp_dir().join(format!("open-eqms-year-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let mut mbox = String::new();
    for i in 0..count {
        mbox.push_str(&format!(
            "From x\nFrom: Person {p} <p{p}@x>\nTo: me@x\nSubject: Matter {i} q-{i:04}\nDate: {d} Jan 2026 {h:02}:{m:02}:00 +0000\nMessage-ID: <{i}@x>\nIn-Reply-To: <{r}@x>\n\nSome words about matter {i}, as a letter has them.\n\n",
            p = i % 40,
            d = 1 + i % 28,
            h = i % 24,
            m = i % 60,
            r = i / 3,
        ));
    }
    let file = directory.join("year.mbox");
    std::fs::write(&file, mbox).unwrap();
    let journal = Journal::at(directory.join("journal"));
    let mut app = DemoApp::new();
    let args = cli::split_command_line(&format!("import-emails \"{}\"", file.display())).unwrap();
    let at = Instant::now();
    let said = session::run_recorded(&mut app, &journal, &args);
    println!(
        "import {count}: {:?}; {}",
        at.elapsed(),
        said.output.stdout.trim()
    );
    let at = Instant::now();
    let mut restored = DemoApp::new();
    session::replay_journal(&mut restored, &journal).unwrap();
    println!("replay: {:?}", at.elapsed());
    for slug in ["communicationtimeline", "communications", "home", "objects"] {
        let at = Instant::now();
        let shown = app.page(slug, None).map(|p| p.tables.len());
        println!(
            "page {slug}: {:?} {:?}",
            at.elapsed(),
            shown.map_err(|_| "none")
        );
    }
    std::fs::remove_dir_all(&directory).ok();
}

#[test]
fn a_list_printed_to_pdf_is_imported_from_its_table() {
    use crate::journal::Journal;
    let directory = std::env::temp_dir().join(format!("open-eqms-pdflist-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let mut report = crate::pdf::Document::new("Customers");
    report.title("Our customers");
    report.paragraph("As agreed at the last review.");
    report.table(
        &["Name", "Code", "Country"].map(str::to_owned),
        &[
            ["Customer-A", "K-1040", "SI"].map(str::to_owned).to_vec(),
            ["Acme", "K-2001", "DE"].map(str::to_owned).to_vec(),
        ],
    );
    let path = directory.join("customers.pdf");
    std::fs::write(&path, report.finish()).unwrap();
    let mut app = DemoApp::new();
    let journal = Journal::at(directory.join("state.journal"));
    let args =
        cli::split_command_line(&format!("import-customers \"{}\"", path.display())).unwrap();
    let said = session::run_recorded(&mut app, &journal, &args);
    assert!(
        said.output.stdout.contains("2 of 2 entries"),
        "{} {}",
        said.output.stdout,
        said.output.stderr
    );
    assert_eq!(app.page("customers", None).unwrap().kpis[0].value, "2");
    std::fs::remove_dir_all(&directory).unwrap();
}

/// Every form the pages offer, filled with whatever its fields take and sent, then again with
/// only what must be said. A command may refuse a value and say why; it may not stop half way,
/// and every page must still open afterwards.
#[test]
fn every_form_can_be_sent_and_nothing_is_left_half_done() {
    use crate::view_model::{FieldArg, FieldKind};
    let mut app = DemoApp::new();
    for line in QUALITY_SCENARIO.lines() {
        run_ok(&mut app, line);
    }
    run_ok(&mut app, "add-customer Customer-A --code=K-1");
    run_ok(
        &mut app,
        r#"add-production-order Run --product=P --quantity=10 --due=2026-12-20"#,
    );
    run_ok(
        &mut app,
        "receive-lot Granulate --lot=L-1 --date=2026-12-01 --quantity=30",
    );
    run_ok(
        &mut app,
        r#"log-meeting-item Item --meeting=production --date=2026-12-07"#,
    );
    run_ok(
        &mut app,
        r#"add-claim Burrs --customer=K-1 --received=2026-12-01"#,
    );
    let path = std::env::temp_dir().join(format!("open-eqms-forms-{}", std::process::id()));
    let journal = crate::journal::Journal::at(path.clone());
    let mut forms = app.workspace_start_forms(None).unwrap();
    for id in crate::view_model::AVAILABLE_PAGES {
        let page = app.page(id, None).unwrap();
        let rows = page
            .tables
            .iter()
            .filter_map(|t| t.rows.first())
            .map(|r| Some(r.id.clone()))
            .collect::<Vec<_>>();
        let selects = std::iter::once(None).chain(rows).collect::<Vec<_>>();
        for select in &selects {
            // A row a page cannot be opened on is another test's matter.
            let Ok(page) = app.page(id, select.as_deref()) else {
                continue;
            };
            for action in &page.actions {
                if let crate::actions::ActionClick::Form(button) =
                    crate::actions::action_click(&action.command)
                {
                    forms.extend(app.easy_form(select.as_deref(), button, false).ok());
                }
            }
        }
    }
    let mut unique: Vec<crate::view_model::ActionForm> = Vec::new();
    for form in forms {
        if !unique.iter().any(|known| known == &form) {
            unique.push(form);
        }
    }
    assert!(unique.len() > 120, "only {} forms", unique.len());
    let mut n = 0;
    for required_only in [false, true] {
        for form in &unique {
            n += 1;
            let values = form
                .fields()
                .iter()
                .map(|field| {
                    let option = match &field.arg {
                        FieldArg::Option(name) => *name,
                        _ => "",
                    };
                    if required_only && !field.required {
                        return String::new();
                    }
                    if !field.default.is_empty() {
                        return field.default.clone();
                    }
                    match &field.kind {
                        FieldKind::Choice(options) => options
                            .iter()
                            .map(|o| o.0.clone())
                            .find(|v| !v.is_empty())
                            .unwrap_or_default(),
                        FieldKind::Pick { options, .. } => options
                            .first()
                            .map(|o| o.value.to_owned())
                            .unwrap_or_default(),
                        FieldKind::Text => {
                            let label = field.label.to_lowercase();
                            if field.is_date() {
                                "2026-12-10".to_owned()
                            } else if label.contains("month") {
                                "2026-12".to_owned()
                            } else if [
                                "quantity", "number", "amount", "value", "target", "minutes",
                                "hours", "cost", "price", "count", "score", "level", "pieces",
                                "(1-", "rating", "percent", "%", "size", "days", "budget",
                            ]
                            .iter()
                            .any(|w| label.contains(w))
                                || ["quantity"].contains(&option)
                            {
                                "3".to_owned()
                            } else {
                                format!("Test {n}")
                            }
                        }
                    }
                })
                .collect::<Vec<_>>();
            let Ok(line) = form.command_line(&values) else {
                continue;
            };
            let args = cli::split_command_line(&line).unwrap();
            // What makes files is tried where it has a folder of its own.
            if cli::is_sent_out(&args) {
                continue;
            }
            let said = session::run_recorded(&mut app, &journal, &args);
            assert!(
                !said.output.stderr.contains("consistency_status"),
                "{line}\n{}",
                said.output.stderr
            );
        }
    }
    for id in crate::view_model::AVAILABLE_PAGES {
        app.page(id, None)
            .unwrap_or_else(|problem| panic!("{id}: {problem}"));
    }
    std::fs::remove_file(path).ok();
}

#[test]
fn a_moment_that_is_not_one_registers_no_machine() {
    let mut app = DemoApp::new();
    let journal = crate::journal::Journal::at(
        std::env::temp_dir().join(format!("open-eqms-moment-{}", std::process::id())),
    );
    let send = |app: &mut DemoApp, moment: &str| {
        let args = [
            "add-equipment",
            "Press",
            &format!("--registered-at={moment}"),
        ]
        .map(str::to_owned);
        session::run_recorded(app, &journal, &args).output
    };
    for wrong in ["yesterday", "2026-02-30T08:00:00Z", "2026-03-01 08:00"] {
        let said = send(&mut app, wrong);
        assert_ne!(said.exit_code, 0);
        assert!(said.stderr.contains("--registered-at"), "{}", said.stderr);
    }
    // Nothing was made of the refused ones, so the name is still free.
    let said = send(&mut app, "2026-03-01T08:00:00Z");
    assert_eq!(said.exit_code, 0, "{}", said.stderr);
    std::fs::remove_file(
        std::env::temp_dir().join(format!("open-eqms-moment-{}", std::process::id())),
    )
    .ok();
}

#[test]
fn a_record_entered_wrongly_is_corrected_and_the_history_keeps_what_it_said() {
    let mut app = DemoApp::new();
    run_ok(&mut app, "add-record supplier Acme --ppm=120");
    run_ok(&mut app, "add-record supplier Bolts");
    let page = app.page("suppliers", None).unwrap();
    let id = page.first_row().expect("a supplier");
    // The page offers the correction, and its form is filled with what is recorded.
    assert!(page
        .actions
        .iter()
        .any(|action| action.command == "set-record supplier"));
    let form = app.easy_form(Some(&id), "Correct record", false).unwrap();
    let defaults = form
        .fields()
        .iter()
        .map(|field| field.default.clone())
        .collect::<Vec<_>>();
    assert_eq!(defaults[0], "Acme");
    assert!(defaults.contains(&"120".to_owned()), "{defaults:?}");
    // Sent as it stands it changes nothing, and says so.
    let line = form.command_line(&defaults).unwrap();
    assert!(run_rejected(&mut app, &line).contains("nothing to change"));

    run_ok(
        &mut app,
        &format!("set-record {id} --new-name=\"Acme d.o.o.\" --ppm=12,5"),
    );
    let now = app.page("suppliers", Some(&id)).unwrap();
    let said = format!("{:?}", now.detail);
    assert!(
        said.contains("Acme d.o.o.") && said.contains("12.5"),
        "{said}"
    );
    // A name another record has, a number that is none, and a field there is not are refused.
    for wrong in ["--new-name=bolts", "--ppm=many", "--colour=red"] {
        run_rejected(&mut app, &format!("set-record {id} {wrong}"));
    }
    // A field emptied in the form takes the value away.
    let form = app.easy_form(Some(&id), "Correct record", false).unwrap();
    let emptied = form
        .fields()
        .iter()
        .map(|field| {
            if field.label == "PPM" {
                String::new()
            } else {
                field.default.clone()
            }
        })
        .collect::<Vec<_>>();
    let line = form.command_line(&emptied).unwrap();
    assert!(line.contains("--ppm=-"), "{line}");
    run_ok(&mut app, &line);
    run_rejected(&mut app, "set-record q-9999 --ppm=1");
}

#[test]
fn a_catalog_failure_is_corrected_and_the_analyses_keep_their_own_words() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        "add-catalog-failure production Jam --effect=Stop --severity=5",
    );
    run_ok(
        &mut app,
        "add-catalog-failure production Crack --effect=Leak --severity=7",
    );
    let page = app.page("failurecatalog", None).unwrap();
    let id = page.first_row().expect("a pattern");
    let form = app.easy_form(Some(&id), "Correct pattern", false).unwrap();
    let mut values = form
        .fields()
        .iter()
        .map(|field| field.default.clone())
        .collect::<Vec<_>>();
    assert_eq!(values, ["Jam", "Stop", "", "5"]);
    values[2] = "Worn guide".to_owned();
    values[3] = "8".to_owned();
    run_ok(&mut app, &form.command_line(&values).unwrap());
    let said = format!(
        "{:?}",
        app.page("failurecatalog", Some(&id)).unwrap().detail
    );
    assert!(said.contains("Worn guide") && said.contains('8'), "{said}");
    run_ok(&mut app, &format!("set-catalog-failure {id} --cause=-"));
    for wrong in ["--mode=crack", "--effect=-", "--severity=11", "--mode=Jam"] {
        run_rejected(&mut app, &format!("set-catalog-failure {id} {wrong}"));
    }
}

#[test]
fn a_claim_an_order_and_a_customer_typed_wrongly_are_corrected_within_their_rules() {
    let mut app = DemoApp::new();
    run_ok(&mut app, "add-customer Acme --code=A1");
    run_ok(
        &mut app,
        "add-production-order PO-1 --product=Lid --quantity=10 --due=2027-01-10",
    );
    run_ok(
        &mut app,
        "add-claim Crack --customer=A1 --received=2026-12-01 --quantity=3",
    );
    let id_of = |app: &mut DemoApp, page: &str| app.page(page, None).unwrap().first_row().unwrap();
    let order = id_of(&mut app, "production");
    let claim = id_of(&mut app, "claims");
    let customer = id_of(&mut app, "customers");

    // Each page offers the correction, and the form says what is recorded.
    for (page, slug) in [
        ("production", "order"),
        ("claims", "claim"),
        ("customers", "customer"),
    ] {
        let wanted = format!("set-record {slug}");
        let actions = app.page(page, None).unwrap().actions;
        assert!(
            actions.iter().any(|action| action.command == wanted),
            "{page}"
        );
    }
    for id in [&order, &claim, &customer] {
        let form = app.easy_form(Some(id), "Correct record", false).unwrap();
        let said = form
            .fields()
            .iter()
            .map(|field| field.default.clone())
            .collect::<Vec<_>>();
        // Sent as it stands it changes nothing.
        match form.command_line(&said) {
            Ok(line) => assert!(run_rejected(&mut app, &line).contains("nothing to change")),
            Err(refusal) => panic!("{id}: {refusal}"),
        }
    }

    // The simple view offers it where it can be done, after the tasks.
    for area in ["claims", "production"] {
        let sheet = app.easy_area_sheet(area, None).unwrap();
        let button = sheet.buttons.last().unwrap();
        assert_eq!(button.label, "Correct record", "{area}");
        assert!(button.form.is_some(), "{area}");
    }

    run_ok(
        &mut app,
        &format!("set-record {order} --due=2027-02-01 --quantity=12"),
    );
    run_ok(
        &mut app,
        &format!("set-record {claim} --received=2026-12-02 --description=\"Split edge\""),
    );
    run_ok(&mut app, &format!("set-record {customer} --country=AT"));
    for wrong in [
        format!("set-record {order} --due=2027-02-31"),
        format!("set-record {order} --quantity=1.5"),
        format!("set-record {order} --start=2027-02-01 --end=2027-01-01"),
        format!("set-record {customer} --new-name=Other"),
        format!("set-record {customer} --code=B2"),
        format!("set-record {claim} --pattern=nothing"),
    ] {
        run_rejected(&mut app, &wrong);
    }
    // What is made already is not undone by a smaller order, and a finished one stays.
    run_ok(&mut app, &format!("report-production {order} 5"));
    assert!(run_rejected(&mut app, &format!("set-record {order} --quantity=4")).contains("done"));
    run_ok(&mut app, &format!("report-production {order} 12"));
    assert!(run_rejected(&mut app, &format!("set-record {order} --mix=M2")).contains("completed"));
}

#[test]
fn what_another_program_added_is_read_again_without_a_restart() {
    let path = temp_journal_path("read-again");
    let _ = std::fs::remove_file(&path);
    let (window, other) = (
        journal::Journal::at(path.clone()),
        journal::Journal::at(path.clone()),
    );
    let mut app = DemoApp::new();
    session::replay_journal(&mut app, &window).unwrap();
    app.set_ai_lead(true);
    assert!(!session::reload_if_grown(&mut app, &window).unwrap());

    let mut elsewhere = DemoApp::new();
    session::replay_journal(&mut elsewhere, &other).unwrap();
    session::run_recorded(&mut elsewhere, &other, &command(&["register-asset"]));
    assert!(session::reload_if_grown(&mut app, &window).unwrap());
    assert_eq!(app.object_count(), elsewhere.object_count());
    assert!(app.ai_lead());
    // Now it may write again.
    let recorded = session::run_recorded(&mut app, &window, &command(&["register-asset"]));
    assert!(
        recorded.journal_error.is_none(),
        "{:?}",
        recorded.journal_error
    );
    // A file that is gone does not empty what is held.
    std::fs::remove_file(&path).unwrap();
    assert!(!session::reload_if_grown(&mut app, &window).unwrap());
    assert!(app.object_count() > 0);
}

#[test]
fn a_meeting_item_typed_wrongly_is_corrected() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        "log-meeting-item Jam --meeting=production --date=2026-12-01 --line=L1",
    );
    let page = app.page("meetings", None).unwrap();
    assert!(page
        .actions
        .iter()
        .any(|action| action.command == "set-record meeting-item"));
    let id = page.first_row().expect("an item");
    let form = app.easy_form(Some(&id), "Correct record", false).unwrap();
    let said = form
        .fields()
        .iter()
        .map(|field| field.default.clone())
        .collect::<Vec<_>>();
    assert!(run_rejected(&mut app, &form.command_line(&said).unwrap()).contains("nothing"));
    run_ok(
        &mut app,
        &format!(
            "set-record {id} --date=2026-12-02 --cause=machine --downtime=0 --done=2026-12-03"
        ),
    );
    for wrong in ["--cause=luck", "--downtime=1.5", "--date=-"] {
        run_rejected(&mut app, &format!("set-record {id} {wrong}"));
    }
    // A done day typed by mistake is taken away again.
    run_ok(&mut app, &format!("set-record {id} --done=-"));
}

/// Sends the correction form of a record unchanged, which must change nothing.
fn unchanged_form_is_refused(app: &mut DemoApp, id: &str) {
    let form = app.easy_form(Some(id), "Correct record", false).unwrap();
    let said = form
        .fields()
        .iter()
        .map(|field| field.default.clone())
        .collect::<Vec<_>>();
    let line = form.command_line(&said).unwrap();
    let refused = run_rejected(app, &line);
    assert!(refused.contains("nothing to change"), "{line}: {refused}");
}

/// The first record a page lists, after checking that the page offers its correction.
fn correctable_on(app: &mut DemoApp, page: &str, command: &str) -> String {
    let page = app.page(page, None).unwrap();
    assert!(
        page.actions.iter().any(|action| action.command == command),
        "{command}"
    );
    page.first_row().expect("a record")
}

#[test]
fn receipts_checks_calibrations_and_reviews_are_corrected() {
    let mut app = DemoApp::new();
    run_ok(&mut app, "add-receiving-inspection Steel --supplier=Acme --date=2026-12-01 --delivered=100 --checked=10 --result=accepted");
    let id = correctable_on(&mut app, "testresults", "set-record receiving");
    unchanged_form_is_refused(&mut app, &id);
    for wrong in ["--checked=101", "--result=rejected", "--delivered=9.5"] {
        run_rejected(&mut app, &format!("set-record {id} {wrong}"));
    }
    run_ok(
        &mut app,
        &format!("set-record {id} --result=rejected --findings=Rust --delivery-note=DN-7"),
    );

    run_ok(&mut app, "add-sample-check Diameter --kind=measurement --subject=Bolt --sample=1 --date=2026-12-02 --lower=9 --upper=11 --measured=10");
    let check = app.page("testresults", None).unwrap().tables[1].rows[0]
        .id
        .clone();
    unchanged_form_is_refused(&mut app, &check);
    // The form keeps sending the old result; the corrected value decides it.
    let form = app
        .easy_form(Some(&check), "Correct record", false)
        .unwrap();
    let said = form
        .fields()
        .iter()
        .map(|field| {
            if field.default == "10" {
                "12".to_owned()
            } else {
                field.default.clone()
            }
        })
        .collect::<Vec<_>>();
    let line = form.command_line(&said).unwrap();
    assert!(run_ok(&mut app, &line).contains("result=fail"), "{line}");
    for wrong in ["--result=pass", "--lower=20", "--measured=-"] {
        run_rejected(&mut app, &format!("set-record {check} {wrong}"));
    }

    run_ok(
        &mut app,
        "add-calibration Caliper --date=2026-12-01 --next=2027-12-01 --result=pass",
    );
    let id = correctable_on(&mut app, "calibration", "set-record calibration");
    unchanged_form_is_refused(&mut app, &id);
    run_rejected(&mut app, &format!("set-record {id} --next=2026-11-30"));
    run_ok(
        &mut app,
        &format!("set-record {id} --next=2028-01-15 --by=Lab --result=adjusted"),
    );

    run_ok(&mut app, "add-management-review Q4 --date=2026-12-03");
    let id = correctable_on(&mut app, "managementreview", "set-record management-review");
    unchanged_form_is_refused(&mut app, &id);
    run_ok(
        &mut app,
        &format!("set-record {id} --decisions=\"Buy a gauge\" --next=2027-03-01"),
    );
}

#[test]
fn a_lot_and_a_delivery_are_corrected_and_what_follows_from_them_moves_along() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        "receive-lot Steel --lot=A1 --date=2026-12-01 --quantity=100",
    );
    run_ok(
        &mut app,
        "receive-lot Steel --lot=A2 --date=2026-12-02 --quantity=50",
    );
    let lot = correctable_on(&mut app, "inventory", "set-record lot");
    run_ok(&mut app, &format!("issue-lot {lot} 30 --date=2026-12-03"));
    unchanged_form_is_refused(&mut app, &lot);
    for wrong in ["--quantity=29", "--lot=A2", "--expires=2026-11-01"] {
        run_rejected(&mut app, &format!("set-record {lot} {wrong}"));
    }
    run_ok(&mut app, &format!("set-record {lot} --quantity=80"));
    // 50 are left of the 80, so 51 cannot be issued.
    run_rejected(&mut app, &format!("issue-lot {lot} 51 --date=2026-12-04"));
    run_ok(&mut app, &format!("issue-lot {lot} 50 --date=2026-12-04"));

    run_ok(&mut app, "add-customer Customer-A --code=K-1040");
    run_ok(&mut app, "add-sales-order PO-1 --customer=K-1040 --date=2026-12-01 --product=Profile --quantity=100 --delivery=2026-12-20");
    let order = app.page("customers", None).unwrap().tables[1].rows[0]
        .id
        .clone();
    run_ok(
        &mut app,
        &format!("add-delivery LS-1 --order={order} --date=2026-12-10 --quantity=60"),
    );
    let delivery = correctable_on(&mut app, "delivery", "set-record delivery");
    unchanged_form_is_refused(&mut app, &delivery);
    run_rejected(&mut app, &format!("set-record {delivery} --quantity=101"));
    run_ok(
        &mut app,
        &format!("set-record {delivery} --quantity=70 --carrier=Fast"),
    );
    let said = run_ok(&mut app, &format!("set-record {delivery} --quantity=100"));
    assert!(said.contains("the order is delivered"), "{said}");
    run_rejected(&mut app, &format!("set-record {delivery} --quantity=99"));
    // The rest of a delivery note can still be put right.
    run_ok(&mut app, &format!("set-record {delivery} --carrier=Slow"));
}

#[test]
fn an_issue_typed_wrongly_is_corrected_and_the_lot_follows() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        "receive-lot Steel --lot=A1 --date=2026-12-01 --quantity=100 --expires=2026-12-20",
    );
    let lot = correctable_on(&mut app, "inventory", "set-record lot");
    run_ok(&mut app, &format!("issue-lot {lot} 30 --date=2026-12-03"));
    run_ok(
        &mut app,
        "add-production-order Run --product=Profile --quantity=5 --due=2026-12-30",
    );
    let order = app.page("production", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    let issue = app.page("inventory", None).unwrap().tables[1].rows[0]
        .id
        .clone();
    unchanged_form_is_refused(&mut app, &issue);
    for wrong in [
        "--quantity=101",
        "--quantity=0",
        "--quantity=1.5",
        "--date=2026-12-21",
        "--reason=haste",
        "--order=lot-nothing",
    ] {
        run_rejected(&mut app, &format!("set-record {issue} {wrong}"));
    }
    run_ok(
        &mut app,
        &format!("set-record {issue} --quantity=80 --order={order}"),
    );
    // 20 are left of the 100.
    run_rejected(&mut app, &format!("issue-lot {lot} 21 --date=2026-12-04"));
    run_ok(&mut app, &format!("set-record {issue} --quantity=100"));
    run_rejected(&mut app, &format!("issue-lot {lot} 1 --date=2026-12-04"));
    run_ok(&mut app, &format!("set-record {issue} --quantity=10"));
    run_ok(&mut app, &format!("issue-lot {lot} 90 --date=2026-12-04"));
    unchanged_form_is_refused(&mut app, &issue);
    // The order is taken away again, as the form does it: the field set to "(none)".
    let form = app
        .easy_form(Some(&issue), "Correct record", false)
        .unwrap();
    let said = form
        .fields()
        .iter()
        .map(|field| {
            if field.default == order {
                String::new()
            } else {
                field.default.clone()
            }
        })
        .collect::<Vec<_>>();
    let line = form.command_line(&said).unwrap();
    assert!(line.contains("--order=-"), "{line}");
    run_ok(&mut app, &line);
    // After the last day of use an issue is a deviation, and its reason stays.
    run_ok(
        &mut app,
        &format!("set-record {issue} --date=2026-12-21 --reason=Trial"),
    );
    run_rejected(&mut app, &format!("set-record {issue} --reason=-"));
}

#[test]
fn a_stop_of_a_machine_is_picked_on_the_operations_page_and_corrected() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#,
    );
    let machine = app.page("operations", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    run_ok(
        &mut app,
        &format!("report-downtime {machine} 600 --reason=breakdown"),
    );
    let page = app.page("operations", Some(&machine)).unwrap();
    assert!(page
        .actions
        .iter()
        .any(|action| action.command == "set-record downtime"));
    let stop = page
        .tables
        .iter()
        .find(|table| table.title.starts_with("Downtime of"))
        .unwrap()
        .rows[0]
        .id
        .clone();
    // Picking the stop keeps the machine on the page, and its form is the stop's.
    let picked = app.page("operations", Some(&stop)).unwrap();
    assert_eq!(picked.title, page.title);
    unchanged_form_is_refused(&mut app, &stop);
    for wrong in [
        "--minutes=0",
        "--minutes=20000",
        "--reason=-",
        "--date=2026-02-30",
        "--new-name=X",
    ] {
        let output = run_line(&mut app, &format!("set-record {stop} {wrong}"));
        assert_ne!(output.exit_code, 0, "{wrong}");
    }
    run_ok(
        &mut app,
        &format!("set-record {stop} --minutes=60 --note=\"Belt\""),
    );
    let said = format!(
        "{:?}",
        app.page("operations", Some(&machine)).unwrap().tables
    );
    assert!(said.contains("Belt") && !said.contains("600"), "{said}");
}

#[test]
fn a_mass_of_waste_entered_wrongly_is_corrected() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"add-production-order "Run" --product=Housing --quantity=100 --due=2026-12-20"#,
    );
    let order = app.page("production", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    run_ok(
        &mut app,
        &format!("report-scrap {order} 5 --reason=process"),
    );
    let scrap = app.page("waste", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    run_ok(
        &mut app,
        &format!("record-waste {scrap} 125 --disposition=recycle --stream=Chips --contractor=Acme"),
    );
    let page = app.page("waste", None).unwrap();
    assert!(page
        .actions
        .iter()
        .any(|action| action.command == "set-record waste"));
    let waste = page
        .tables
        .iter()
        .find(|table| table.title == "Waste records")
        .unwrap()
        .rows[0]
        .id
        .clone();
    assert!(app.page("waste", Some(&waste)).is_ok());
    unchanged_form_is_refused(&mut app, &waste);
    // Reused material stays in the plant, so nobody takes it away.
    run_rejected(&mut app, &format!("set-record {waste} --disposition=reuse"));
    run_rejected(&mut app, &format!("set-record {waste} --kg=0"));
    run_ok(
        &mut app,
        &format!("set-record {waste} --kg=12,5 --disposition=reuse --contractor=-"),
    );
    let said = format!("{:?}", app.page("waste", None).unwrap().kpis);
    assert!(said.contains("12.50 kg"), "{said}");
}

/// A line that names its own record is a link in the browser and can be clicked in the
/// window, so its page must take it as the picked one.
#[test]
fn a_record_picked_from_any_list_does_not_turn_its_page_into_an_error() {
    let (mut app, _) = with_a_record_of_every_menu_register();
    let first = |app: &mut DemoApp, page: &str, title: &str| {
        app.page(page, None)
            .unwrap()
            .tables
            .iter()
            .find(|table| table.title.starts_with(title))
            .unwrap_or_else(|| panic!("{page} has no {title}"))
            .rows[0]
            .id
            .clone()
    };
    run_ok(
        &mut app,
        r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#,
    );
    let machine = first(&mut app, "operations", "Machines");
    run_ok(
        &mut app,
        &format!(
            r#"add-production-order Run --product=Housing --quantity=100 --due=2026-12-20 --machine={machine}"#
        ),
    );
    let order = first(&mut app, "production", "");
    for line in [
        format!("report-shift {order} --date=2026-12-01 --shift=1 --outcome=realised --quantity=10"),
        format!("report-scrap {order} 3 --reason=process"),
        format!("report-downtime {machine} 30 --reason=breakdown"),
        format!("add-maintenance Service --machine={machine} --kind=preventive --planned=2026-12-20"),
        format!("add-activity Start --kind=start_up --date=2026-12-01 --produced=10 --scrap=1 --machine={machine}"),
    ] {
        run_ok(&mut app, &line);
    }
    let scrap = first(&mut app, "waste", "Scrap reports");
    for line in [
        format!("record-waste {scrap} 2 --disposition=disposal --stream=Chips"),
        "receive-lot Steel --lot=A1 --date=2026-12-01 --quantity=100".to_owned(),
        "add-receiving-inspection Steel --supplier=Acme --date=2026-12-01 --delivered=10 --checked=1 --result=accepted".to_owned(),
        "add-sample-check Diameter --kind=visual --subject=Bolt --sample=1 --date=2026-12-02 --result=pass".to_owned(),
        "add-calibration Caliper --date=2026-12-01 --next=2027-12-01 --result=pass".to_owned(),
        "add-management-review Q4 --date=2026-12-03".to_owned(),
        "add-customer Customer-A --code=K-1040".to_owned(),
        "add-sales-order PO-1 --customer=K-1040 --date=2026-12-01 --product=Profile --quantity=100 --delivery=2026-12-20".to_owned(),
        "log-meeting-item Jam --meeting=production --date=2026-12-01".to_owned(),
        "add-claim Burrs --customer=K-1040 --received=2026-12-01".to_owned(),
    ] {
        run_ok(&mut app, &line);
    }
    let lot = first(&mut app, "inventory", "");
    run_ok(
        &mut app,
        &format!("issue-lot {lot} 5 --date=2026-12-02 --order={order}"),
    );
    let sales = first(&mut app, "customers", "Orders");
    run_ok(
        &mut app,
        &format!("add-delivery LS-1 --order={sales} --date=2026-12-10 --quantity=60"),
    );

    let mut failed = std::collections::BTreeSet::new();
    let mut checked = 0;
    for id in crate::view_model::AVAILABLE_PAGES {
        let opened = app.page(id, None).unwrap();
        // Also the lists that only show once a line is picked.
        let mut selections = vec![None];
        selections.extend(
            opened
                .tables
                .iter()
                .filter_map(|table| table.rows.first())
                .map(|row| Some(row.id.clone())),
        );
        for select in selections {
            let Ok(page) = app.page(id, select.as_deref()) else {
                continue;
            };
            for table in &page.tables {
                for row in &table.rows {
                    let own = matches!(
                        row.cells.first(),
                        Some(crate::view_model::Cell::Link(link)) if *link == row.id
                    );
                    if !own || row.id.starts_with("page ") {
                        continue;
                    }
                    checked += 1;
                    if let Err(error) = app.page(id, Some(&row.id)) {
                        failed.insert(format!("{id} / {}: {error}", table.title));
                    }
                }
            }
        }
    }
    assert!(checked > 100, "only {checked} lines were looked at");
    assert!(failed.is_empty(), "{failed:#?}");
    // A shift report typed wrongly is picked in its list and put right.
    let shift = first(&mut app, "production", "Shift reports");
    unchanged_form_is_refused(&mut app, &shift);
    run_rejected(&mut app, &format!("set-record {shift} --quantity=1.5"));
    run_ok(
        &mut app,
        &format!("set-record {shift} --outcome=partial --quantity=9"),
    );
}

#[test]
fn maintenance_and_activities_typed_wrongly_are_corrected() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"register-asset --identity-label="Press P-1" --asset-class=machine --serial-number=P1"#,
    );
    let machine = app.page("operations", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    run_ok(
        &mut app,
        &format!(
            "add-maintenance Servce --machine={machine} --kind=preventive --planned=2026-12-20"
        ),
    );
    let id = correctable_on(&mut app, "maintenance", "set-record maintenance");
    unchanged_form_is_refused(&mut app, &id);
    run_rejected(&mut app, &format!("set-record {id} --planned=2026-13-01"));
    run_ok(
        &mut app,
        &format!("set-record {id} --new-name=Service --planned=2026-12-21"),
    );
    run_ok(
        &mut app,
        &format!("set-maintenance-status {id} in_progress"),
    );
    run_ok(&mut app, &format!("set-maintenance-status {id} completed"));
    let refused = run_rejected(&mut app, &format!("set-record {id} --kind=corrective"));
    assert!(refused.contains("completed"), "{refused}");

    run_ok(
        &mut app,
        "add-activity Start --kind=start_up --date=2026-12-01 --produced=100 --scrap=40",
    );
    let activity = app.page("activity", None).unwrap();
    assert!(activity
        .actions
        .iter()
        .any(|action| action.command == "set-record activity"));
    let id = activity.first_row().expect("an activity");
    unchanged_form_is_refused(&mut app, &id);
    run_ok(&mut app, &format!("set-record {id} --scrap=4"));
}

#[test]
fn a_value_read_from_a_gauge_keeps_the_gauge_and_the_day() {
    let mut lines = Vec::new();
    let mut app = quality_app();
    let mut run = |app: &mut DemoApp, line: &str| {
        lines.push(line.to_owned());
        run_ok(app, line)
    };
    run(
        &mut app,
        r#"add-equipment "Digital calliper" --class=measuring_equipment --calibration-every=365 --calibration-due=2027-01-31"#,
    );
    let sheet = app.measure_sheet("q-0012").unwrap();
    assert_eq!(sheet.gauges.len(), 1);
    assert_eq!(sheet.gauge, None);
    assert_eq!(sheet.required(), "20-30 C");
    let mut bare = sheet.clone();
    bare.requirement = ">= 55".to_owned();
    assert_eq!(bare.required(), ">= 55 C");
    let gauge = sheet.gauges[0].0.clone();

    // What a gauge types becomes an ordinary command.
    let line = app
        .measure_line("q-0012", "+024,50", &gauge, "2026-12-14", "")
        .unwrap();
    assert_eq!(
        line,
        format!("record-value q-0012 24.50 --gauge={gauge} --date=2026-12-14")
    );
    let said = run(&mut app, &line);
    assert!(
        said.contains("(measured); within 20-30 C") && !said.contains("CAUTION"),
        "{said}"
    );
    for (typed, gauge, day) in [
        ("25 mm", gauge.as_str(), "2026-12-14"),
        ("abc", gauge.as_str(), "2026-12-14"),
        ("25", "", "2026-12-14"),
        ("25", "q-0012", "2026-12-14"),
        ("25", gauge.as_str(), ""),
    ] {
        assert!(
            app.measure_line("q-0012", typed, gauge, day, "").is_err(),
            "{typed:?} {gauge:?} {day:?}"
        );
    }
    assert!(run_rejected(
        &mut app,
        &format!("record-value q-0012 25 --gauge={gauge} --date=14.12.2026")
    )
    .contains("YYYY-MM-DD"));
    assert!(run_rejected(
        &mut app,
        &format!("record-value q-0012 25 --gauge={gauge} --basis=declared --reference=x")
    )
    .contains("only a measured value"));

    // Past its calibration on that day: recorded as it was, with the caution said.
    let said = run(
        &mut app,
        &format!("record-value q-0012 31 --gauge={gauge} --date=2027-02-01"),
    );
    assert!(said.contains("OUTSIDE the requirement"), "{said}");
    assert!(
        said.contains(&format!("calibration of {gauge} was due 2027-01-31")),
        "{said}"
    );

    // An index from a handful of values is shown as preliminary.
    let page = app.page("spc", Some("q-0012")).unwrap();
    let early = page
        .findings
        .iter()
        .find(|finding| finding.title == "the capability is preliminary")
        .expect("a finding");
    assert!(
        early.items[0].contains("2 values of the usual 100"),
        "{early:?}"
    );
    let cpk = page.kpis.iter().find(|kpi| kpi.label == "Cpk").unwrap();
    assert!(cpk.foot.ends_with(", preliminary"), "{cpk:?}");

    let sheet = app.measure_sheet("q-0012").unwrap();
    assert_eq!(sheet.gauge.as_deref(), Some(gauge.as_str()));
    assert_eq!(sheet.lines[0].within, Some(false));
    assert_eq!(sheet.lines[1].value, "24.50");

    // The gauge can be asked what was measured with it.
    let measured = |app: &mut DemoApp| {
        app.object_card_at(&gauge, None)
            .unwrap()
            .properties
            .into_iter()
            .find(|(name, _)| name == "measured q-0012")
            .map(|(_, value)| format!("{value:?}"))
    };
    let span = measured(&mut app).expect("a line for q-0012");
    assert!(
        span.contains("2 values from 2026-12-14 to 2027-02-01"),
        "{span}"
    );

    // A wrong reading gives the earlier one back, with its day; it is no longer counted.
    run(&mut app, "mark-value-wrong q-0012 2 --reason=typed");
    let card = app.object_card_at("q-0012", None).unwrap();
    let property = |name: &str| {
        card.properties
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, value)| format!("{value:?}"))
            .unwrap_or_default()
    };
    assert!(property("value date").contains("2026-12-14"));
    assert!(card.actions.iter().any(|form| form.verb == "measure"));
    assert!(measured(&mut app)
        .unwrap()
        .contains("1 value on 2026-12-14"));

    // The SPC page shows both, and offers to measure.
    let page = app.page("spc", Some("q-0012")).unwrap();
    let values = page
        .tables
        .iter()
        .find(|table| table.title == "Recorded values")
        .unwrap();
    assert!(values.columns.iter().any(|column| column == "Gauge"));
    assert!(page
        .actions
        .iter()
        .any(|action| action.command == "measure q-0012"));
    let mut fresh = quality_app();
    let before_values = fresh.easy_area_sheet("spc", None).unwrap();
    assert_eq!(
        before_values
            .buttons
            .iter()
            .map(|button| button.label)
            .collect::<Vec<_>>(),
        ["New gauge", "Measure", "Record value"]
    );
    // The gauge is registered from that button, with what calibration needs.
    let new_gauge = before_values.buttons[0].form.as_ref().unwrap();
    let line = new_gauge
        .command_line(&["Height gauge", "", "", "", "", "365", "2027-03-01"].map(str::to_owned))
        .unwrap();
    assert_eq!(
        line,
        "add-equipment \"Height gauge\" --class=measuring_equipment --calibration-every=365 \
         --calibration-due=2027-03-01"
    );
    run_ok(&mut fresh, &line);
    assert_eq!(fresh.measure_sheet("q-0012").unwrap().gauges.len(), 1);
    let buttons = fresh.easy_area_sheet("spc", None).unwrap().buttons;
    assert!(buttons.iter().all(|button| button.label != "New gauge"));
    let form = app
        .easy_area_sheet("spc", None)
        .unwrap()
        .buttons
        .into_iter()
        .find(|button| button.label == "Measure")
        .and_then(|button| button.form)
        .expect("a button");
    assert_eq!(form.verb, "measure");

    // The journal gives the same state again.
    let mut restored = quality_app();
    for line in &lines {
        run_ok(&mut restored, line);
    }
    assert_eq!(
        run_ok(&mut restored, "value-history q-0012"),
        run_ok(&mut app, "value-history q-0012")
    );
}

#[test]
fn a_gage_study_is_measured_reading_by_reading_and_recorded_whole() {
    let mut lines = Vec::new();
    let mut app = quality_app();
    let mut run = |app: &mut DemoApp, line: &str| {
        lines.push(line.to_owned());
        run_ok(app, line)
    };
    // Without a gauge there is nothing to measure with.
    let measure_study = |app: &mut DemoApp| {
        app.easy_area_sheet("msa", None)
            .unwrap()
            .buttons
            .into_iter()
            .find(|button| button.label == "Measure study")
            .expect("a button")
            .form
    };
    assert!(measure_study(&mut app).is_none());
    run(
        &mut app,
        r#"add-equipment "Probe" --class=measuring_equipment"#,
    );
    run(
        &mut app,
        "add-control q-0012 --method=spc_chart --technique=thermocouple --sample=1 --frequency=daily --reaction=stop",
    );
    let form = measure_study(&mut app).expect("a form");
    assert_eq!(form.verb, "measure-study");
    let gauge = app.measure_sheet("q-0012").unwrap().gauges[0].0.clone();
    let page = app.page("spc", None).unwrap();
    assert!(page.actions.is_empty(), "{:?}", page.actions);
    let control = app
        .msa_form()
        .unwrap()
        .fields()
        .into_iter()
        .find_map(|field| match &field.kind {
            crate::view_model::FieldKind::Choice(choices) if field.label.starts_with("Control") => {
                Some(choices[0].0.clone())
            }
            _ => None,
        })
        .unwrap();

    // The filled-in form starts the study; what it lacks is taken from the control.
    let values = form
        .fields()
        .iter()
        .map(|field| match field.label.as_str() {
            "Study" => "Probe on water".to_owned(),
            "Gauge" => gauge.clone(),
            "Appraisers" => "2".to_owned(),
            "Parts" => "3".to_owned(),
            "Trials each" => "2".to_owned(),
            label if label.starts_with("Control") => control.clone(),
            _ => String::new(),
        })
        .collect::<Vec<_>>();
    let line = form.command_line(&values).unwrap();
    let mut session = app.gage_session(&line, "2026-12-14").unwrap();
    assert_eq!(
        (
            session.total(),
            session.date.as_str(),
            session.unit.as_str()
        ),
        (12, "2026-12-14", "C")
    );
    assert_eq!(session.tolerance.as_deref(), Some("10"));
    for (wrong, why) in [
        (
            line.replace("--appraisers=2", "--appraisers=1"),
            "appraisers",
        ),
        (line.replace("--parts=3", "--parts=11"), "parts"),
        (line.replace(&gauge, "q-0012"), "equipment"),
        (format!("{line} --tolerance=-1"), "tolerance"),
    ] {
        let refusal = app.gage_session(&wrong, "2026-12-14").unwrap_err();
        assert!(refusal.to_lowercase().contains(why), "{wrong}: {refusal}");
    }

    let before = app.history_last_position();
    let mut reading = 0;
    while let Some(turn) = session.next() {
        reading += 1;
        let typed = format!("2{},{}", turn.part, (reading % 3) + turn.appraiser);
        session.enter(&typed).unwrap();
    }
    assert_eq!(
        app.history_last_position(),
        before,
        "nothing until it is whole"
    );
    let line = session.command_line().unwrap();
    let said = run(&mut app, &line);
    assert!(said.contains("2 appraisers, 3 parts, 2 trials"), "{said}");

    // The study shows its figures, says it is small, and the gauge knows of it.
    let page = app.page("msa", None).unwrap();
    let study = page.tables[0].rows[0].id.clone();
    let page = app.page("msa", Some(&study)).unwrap();
    assert!(page
        .findings
        .iter()
        .any(|finding| finding.title == "reduced confidence: a small study"));
    let card = app.object_card_at(&gauge, None).unwrap();
    assert!(card.properties.iter().any(|(name, value)| {
        name == &format!("study {study}") && format!("{value:?}").contains("Probe on water")
    }));

    // The shell knows the same words the buttons carry, and changes nothing with them.
    let before = app.history_last_position();
    let sheet = run_ok(&mut app, "measure q-0012");
    assert!(sheet.contains("requirement: 20-30 C") && sheet.contains("record one:"));
    assert!(run_ok(&mut app, "measure-study").contains("add-msa-study"));
    assert_eq!(app.history_last_position(), before);

    let mut restored = quality_app();
    for line in &lines {
        run_ok(&mut restored, line);
    }
    assert_eq!(
        restored.page("msa", Some(&study)).unwrap().kpis,
        app.page("msa", Some(&study)).unwrap().kpis
    );
}

#[test]
fn a_measurement_file_is_taken_in_once_and_replays_without_it() {
    let journal_path = temp_journal_path("aqdef");
    let _ = std::fs::remove_file(&journal_path);
    let file = journal_path.with_extension("dfq");
    let values = |first: &str, second: &str, at: &str| {
        format!("{first}\u{14}0\u{14}{at}\u{0f}{second}\u{14}0\u{14}{at}\r\n")
    };
    let text = format!(
        "K0100 2\r\nK1001/1 4711\r\nK1002/1 Shaft\r\nK2002/1 Bore\r\nK2142/1 mm\r\n\
         K2110/1 9.9\r\nK2111/1 10.1\r\nK2002/2 Length\r\nK2142/2 mm\r\n{}{}",
        values("10,02", "55.1", "3.11.2026/08:15:00"),
        values("10,02", "55.2", "3.11.2026/08:15:00"),
    );
    std::fs::write(&file, &text).unwrap();
    let line = format!("import-aqdef \"{}\"", file.display());

    let journal = journal::Journal::at(journal_path.clone());
    let mut app = DemoApp::new();
    let (said, ok) = session::run_line(&mut app, &journal, &line);
    assert!(ok, "{said}");
    assert!(
        said.contains("4 values recorded, 0 were recorded before"),
        "{said}"
    );
    let (again, ok) = session::run_line(&mut app, &journal, &line);
    assert!(ok, "{again}");
    assert!(
        again.contains("0 values recorded, 4 were recorded before"),
        "{again}"
    );

    // The same file with more in it gives only what is new.
    std::fs::write(
        &file,
        format!("{text}{}", values("10.05", "55.3", "4.11.2026/09:00:00")),
    )
    .unwrap();
    let (more, _) = session::run_line(&mut app, &journal, &line);
    assert!(
        more.contains("2 values recorded, 4 were recorded before"),
        "{more}"
    );

    // Another unit for the same characteristic is not converted.
    std::fs::write(
        &file,
        "K1001/1 4711\nK1002/1 Shaft\nK2002/1 Bore\nK2142/1 inch\nK0001/1 0.4\n",
    )
    .unwrap();
    let (other, _) = session::run_line(&mut app, &journal, &line);
    assert!(other.contains("nothing is converted"), "{other}");

    std::fs::remove_file(&file).unwrap();
    let mut replayed = DemoApp::new();
    session::replay_journal(&mut replayed, &journal).unwrap();
    let spc = |app: &mut DemoApp| session::run_line(app, &journal, "show-statistics").0;
    let shown = spc(&mut app);
    assert_eq!(shown, spc(&mut replayed));
    assert!(
        shown.contains("Bore") && shown.contains("Length"),
        "{shown}"
    );
    let _ = std::fs::remove_file(&journal_path);
}

#[test]
fn a_gauge_alone_is_studied_against_a_reference_part() {
    let mut app = quality_app();
    run_ok(
        &mut app,
        r#"add-equipment "Micrometer" --class=measuring_equipment"#,
    );
    let form = app
        .easy_area_sheet("msa", None)
        .unwrap()
        .buttons
        .into_iter()
        .find(|button| button.label == "Type 1 study")
        .and_then(|button| button.form)
        .expect("a gauge is registered");
    assert_eq!(
        (form.verb.as_str(), form.confirm_label()),
        ("measure-type1", "Start")
    );
    let gauge = app.measure_sheet("q-0012").unwrap().gauges[0].0.clone();
    let filled = |tolerance: &str, reference: &str| {
        let values = form
            .fields()
            .iter()
            .map(|field| match field.label.as_str() {
                "Study" => "Micrometer on the 25 mm master".to_owned(),
                "Gauge" => gauge.clone(),
                "Value of the reference part" => reference.to_owned(),
                "Readings" => "10".to_owned(),
                label if label.starts_with("Tolerance") => tolerance.to_owned(),
                label if label.starts_with("Resolution") => "0,02".to_owned(),
                _ => String::new(),
            })
            .collect::<Vec<_>>();
        form.command_line(&values).unwrap()
    };
    assert!(app
        .gage_session(&filled("", "25"), "2026-12-14")
        .unwrap_err()
        .contains("tolerance"));
    assert!(app
        .gage_session(&filled("0.2", "about 25"), "2026-12-14")
        .unwrap_err()
        .contains("reference"));

    let mut session = app
        .gage_session(&filled("0,2", "25,000"), "2026-12-14")
        .unwrap();
    assert_eq!(session.total(), 10);
    for typed in [
        "25,001", "25,003", "25,002", "25,001", "25,003", "25,002", "25,001", "25,003", "25,002",
        "25,002",
    ] {
        session.enter(typed).unwrap();
    }
    let line = session.command_line().unwrap();
    let said = run_ok(&mut app, &line);
    assert!(said.contains("10 readings"), "{said}");

    let listed = app.page("msa", None).unwrap();
    let table = listed
        .tables
        .iter()
        .find(|table| table.title.starts_with("Type 1"))
        .expect("the studies of one gauge");
    let id = table.rows[0].id.clone();
    let page = app.page("msa", Some(&id)).unwrap();
    let kpi = |label: &str| {
        page.kpis
            .iter()
            .find(|kpi| kpi.label == label)
            .unwrap_or_else(|| panic!("{label}"))
    };
    // The scatter is 0.0008165, so Cg = 0.04 / (6 s) = 8.16; the offset 0.002 leaves Cgk 7.35.
    assert_eq!(
        (kpi("Cg").value.as_str(), kpi("Cgk").value.as_str()),
        ("8.16", "7.35")
    );
    assert_eq!(kpi("Bias").value, "0.002");
    assert!(kpi("Cg").foot.contains("capable, small study"));
    let told = page
        .findings
        .iter()
        .flat_map(|finding| finding.items.iter())
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    assert!(told.contains("coarser than 5%"), "{told}");
    assert_eq!(page.charts[0].points.len(), 10);
    assert!(page.charts[0].flagged.is_empty());

    // The gauge knows it was studied, and the shell has the same names.
    let card = app.object_card_at(&gauge, None).unwrap();
    assert!(card
        .properties
        .iter()
        .any(|(name, _)| name == &format!("study {id}")));
    assert!(run_ok(&mut app, "measure-type1").contains("add-type1-study"));
    let refused = run_line(
        &mut app,
        &format!("add-type1-study t --gauge={gauge} --reference=1 --tolerance=1 --values=1,1 --date=2026-12-14"),
    );
    assert_ne!(refused.exit_code, 0);
}

#[test]
fn inspectors_are_compared_with_what_the_parts_are() {
    let mut app = quality_app();
    // No equipment is needed: a visual check has no gauge.
    let form = app
        .easy_area_sheet("msa", None)
        .unwrap()
        .buttons
        .into_iter()
        .find(|button| button.label == "Attribute study")
        .and_then(|button| button.form)
        .expect("a button");
    assert_eq!(
        (form.verb.as_str(), form.confirm_label()),
        ("measure-attribute", "Start")
    );
    let values = form
        .fields()
        .iter()
        .map(|field| match field.label.as_str() {
            "Study" => "Surface check".to_owned(),
            "Appraisers" => "2".to_owned(),
            "Parts" => "5".to_owned(),
            "Trials each" => "2".to_owned(),
            _ => String::new(),
        })
        .collect::<Vec<_>>();
    let line = form.command_line(&values).unwrap();
    let mut session = app.gage_session(&line, "2026-12-14").unwrap();
    assert_eq!(session.total(), 5 + 2 * 5 * 2);
    for ok in ["1", "1", "1", "0", "0"] {
        session.enter(ok).unwrap();
    }
    // The second inspector passes the last bad part both times.
    while let Some(turn) = session.next() {
        let good = turn.part <= 3 || (turn.appraiser == 2 && turn.part == 5);
        session.enter(if good { "ok" } else { "nok" }).unwrap();
    }
    let post = crate::view_model::render_study_html(&session, "/study", None, "/");
    assert!(post.contains("Every answer is in"), "study page");
    let said = run_ok(&mut app, &session.command_line().unwrap());
    assert!(said.contains("2 appraisers, 5 parts, 2 trials"), "{said}");

    let listed = app.page("msa", None).unwrap();
    let table = listed
        .tables
        .iter()
        .find(|table| table.title.starts_with("Attribute"))
        .expect("the attribute studies");
    let id = table.rows[0].id.clone();
    let page = app.page("msa", Some(&id)).unwrap();
    let kpi = |label: &str| {
        page.kpis
            .iter()
            .find(|kpi| kpi.label == label)
            .unwrap_or_else(|| panic!("{label}"))
    };
    assert_eq!(kpi("All right").value, "80%");
    // One of the two bad parts, by one of the two inspectors: 2 of 8 chances.
    assert_eq!(kpi("Misses").value, "25%");
    assert_eq!(kpi("False alarms").value, "0%");
    assert!(kpi("All right")
        .foot
        .contains("not acceptable, small study"));
    let told = page
        .findings
        .iter()
        .flat_map(|finding| finding.items.iter())
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        told.contains("part 5 (bad, passed) by appraiser 2 (2 of 2)"),
        "{told}"
    );
    assert!(run_ok(&mut app, "measure-attribute").contains("add-attribute-study"));

    // The page of a judged study offers the two answers and lists only the last one.
    let mut session = app.gage_session(&line, "2026-12-14").unwrap();
    for ok in ["1", "1", "1", "0", "0", "1", "1"] {
        session.enter(ok).unwrap();
    }
    let html = crate::view_model::render_study_html(&session, "/study", None, "/");
    assert!(
        html.contains("value=\"0\"") && html.contains(">Not OK"),
        "{html}"
    );
    assert_eq!(html.matches("<tr><td>").count(), 1, "{html}");
}

#[test]
fn a_measured_value_says_which_part_it_was_measured_on() {
    let mut app = quality_app();
    run_ok(
        &mut app,
        "add-equipment \"Calliper\" --class=measuring_equipment",
    );
    let gauge = app.measure_sheet("q-0012").unwrap().gauges[0].0.clone();
    for (typed, sample) in [
        ("24", "LOT 7/26"),
        ("25", " LOT 7/26 "),
        ("26", "SN-002"),
        ("27", ""),
    ] {
        let line = app
            .measure_line("q-0012", typed, &gauge, "2026-12-14", sample)
            .unwrap();
        assert_eq!(line.contains("--sample"), !sample.is_empty(), "{line}");
        run_ok(&mut app, &line);
    }
    assert!(app
        .measure_line("q-0012", "25", &gauge, "2026-12-14", "a \"b")
        .is_err());
    assert!(run_rejected(
        &mut app,
        &format!(
            "record-value q-0012 25 --gauge={gauge} --sample={}",
            "x".repeat(81)
        )
    )
    .contains("at most 80"));

    let sheet = app.measure_sheet("q-0012").unwrap();
    let shown = sheet
        .lines
        .iter()
        .map(|line| line.sample.as_str())
        .collect::<Vec<_>>();
    assert_eq!(shown, ["", "SN-002", "LOT 7/26", "LOT 7/26"]);

    // The gauge says which parts it measured, each once: what to find again if it was wrong.
    let card = app.object_card_at(&gauge, None).unwrap();
    let said = card
        .properties
        .iter()
        .find(|(name, _)| name == "measured q-0012")
        .map(|(_, cell)| format!("{cell:?}"))
        .expect("what was measured");
    assert!(said.contains("4 values on 2026-12-14"), "{said}");
    assert!(
        said.contains("parts or batches: SN-002, LOT 7/26\""),
        "{said}"
    );

    let page = app.page("spc", Some("q-0012")).unwrap();
    let values = page
        .tables
        .iter()
        .find(|table| table.title == "Recorded values")
        .unwrap();
    let column = values
        .columns
        .iter()
        .position(|name| name == "Part / batch")
        .unwrap();
    assert!(format!("{:?}", values.rows[1].cells[column]).contains("SN-002"));

    // Marking the current value wrong brings back what the one before was measured on.
    run_ok(&mut app, "mark-value-wrong q-0012 4 --reason=typo");
    let line = app
        .measure_line("q-0012", "25", &gauge, "2026-12-14", "")
        .unwrap();
    run_ok(&mut app, &line);
}

#[test]
fn a_measurement_file_brings_the_batch_of_each_value() {
    let read = crate::aqdef::read(
        "K2002/1 Bore\nK0001/1 10.0\nK0006/1 B-12\n10.1\u{14}0\u{14}\u{14}\u{14}B-13\n",
    )
    .unwrap();
    let samples = read.features[0]
        .readings
        .iter()
        .map(|reading| reading.sample.as_str())
        .collect::<Vec<_>>();
    assert_eq!(samples, ["B-12", "B-13"]);
    let read = crate::aqdef::read("K2002/1 Bore\nK0001/1 10.0\nK0006/1 0\nK0014/1 SN 4\n").unwrap();
    assert_eq!(read.features[0].readings[0].sample, "SN 4");
}

/// The text a report puts on its pages, one string after another.
fn pdf_text(bytes: &[u8]) -> String {
    let file = String::from_utf8_lossy(bytes);
    let mut said = String::new();
    for part in file.split(") Tj") {
        if let Some((_, text)) = part.rsplit_once('(') {
            said.push_str(text);
            said.push('\n');
        }
    }
    said
}

#[test]
fn measurements_and_studies_come_out_as_pdf_reports() {
    let mut app = quality_app();
    run_ok(
        &mut app,
        "add-equipment \"Calliper\" --class=measuring_equipment --calibration-every=365 --calibration-due=2027-01-31",
    );
    let gauge = app.measure_sheet("q-0012").unwrap().gauges[0].0.clone();
    assert!(app.report("record", "q-0012", None).is_err(), "nothing yet");
    for (value, sample) in [("24", "LOT 7"), ("31", "LOT 7"), ("25", "LOT 8")] {
        let line = app
            .measure_line("q-0012", value, &gauge, "2027-02-01", sample)
            .unwrap();
        run_ok(&mut app, &line);
    }
    run_ok(&mut app, "mark-value-wrong q-0012 3 --reason=slip");

    let (name, bytes) = app.report("record", "q-0012", None).unwrap();
    assert_eq!(name, "measurement-q-0012.pdf");
    assert!(bytes.starts_with(b"%PDF-1.4"));
    let text = pdf_text(&bytes);
    for told in [
        "Measurement report: Water temperature @ Quench step",
        "1 of 2 counted values are OUTSIDE the requirement.",
        "LOT 7",
        "no, wrong: slip",
        "2027-01-31",
        "After calibration was",
        "Checked by",
    ] {
        assert!(text.contains(told), "{told}: {text}");
    }
    // The same records give the same file.
    assert_eq!(app.report("record", "q-0012", None).unwrap().1, bytes);

    assert_eq!(app.measured_samples(), ["LOT 7"], "LOT 8 counts no value");
    let (name, bytes) = app.report("batch", "LOT 7", None).unwrap();
    assert_eq!(name, "batch-LOT-7.pdf");
    let text = pdf_text(&bytes);
    assert!(
        text.contains("part / batch LOT 7") && text.contains("OUTSIDE"),
        "{text}"
    );
    assert!(app.report("batch", "LOT 9", None).is_err());
    assert!(run_ok(&mut app, "report batch").contains("LOT 7"));

    // Each kind of study, with every reading in it.
    let readings = "10.0,10.2,10.1,10.3,10.0,10.1,10.2,10.3";
    run_ok(
        &mut app,
        &format!(
            "add-msa-study \"Crossed\" --appraisers=2 --parts=2 --trials=2 --values={readings} --date=2027-02-01"
        ),
    );
    run_ok(
        &mut app,
        &format!(
            "add-type1-study \"Alone\" --gauge={gauge} --reference=10 --tolerance=2 --values=10,10.1,10,9.9,10,10.1,10,9.9,10,10 --date=2027-02-01"
        ),
    );
    run_ok(
        &mut app,
        "add-attribute-study \"Looks\" --appraisers=1 --parts=5 --trials=2 --reference=1,1,1,1,0 --values=1,1,1,1,1,1,1,1,0,0 --date=2027-02-01",
    );
    let listed = app.measurement_records().unwrap();
    assert_eq!(listed.len(), 4);
    if let Ok(folder) = std::env::var("OPEN_EQMS_REPORTS_LOOK") {
        for (id, _) in &listed {
            let (name, bytes) = app.report("record", id, None).unwrap();
            std::fs::write(format!("{folder}/{name}"), bytes).unwrap();
        }
        let (name, bytes) = app.report("batch", "LOT 7", None).unwrap();
        std::fs::write(format!("{folder}/{name}"), bytes).unwrap();
    }
    assert!(run_ok(&mut app, "report record").contains("Type 1: Alone"));
    for (id, words) in &listed {
        let (_, bytes) = app.report("record", id, None).unwrap();
        let text = pdf_text(&bytes);
        let told = match words.split(':').next().unwrap() {
            "Gage R&R" => ["Gage R&R study: Crossed", "Readings as taken", "A2 T2"],
            "Type 1" => ["Type 1 gage study: Alone", "Cgk", "in the band"],
            "Attribute" => ["Attribute agreement study: Looks", "NOK", "Misses"],
            _ => ["Water temperature", "Recorded values", "Cpk"],
        };
        for told in told {
            assert!(text.contains(told), "{words}: {told}: {text}");
        }
        assert!(!text.contains("Type 1 studies: one gauge"), "{text}");
    }

    // The buttons ask of what, the line picked first.
    for (area, button, verb) in [
        ("spc", "PDF report", "report"),
        ("msa", "PDF report", "report"),
    ] {
        let sheet = app.easy_area_sheet(area, None).unwrap();
        let form = sheet
            .buttons
            .iter()
            .find(|b| b.label == button)
            .and_then(|b| b.form.clone())
            .unwrap_or_else(|| panic!("{area}"));
        assert_eq!(
            (form.verb.as_str(), form.confirm_label()),
            (verb, "Make the PDF")
        );
    }
    let form = app.easy_form(Some("q-0012"), "PDF report", false).unwrap();
    assert_eq!(
        form.command_line(&["q-0012".to_owned(), "owner".to_owned()])
            .unwrap(),
        "report record q-0012 --for=owner"
    );
    let form = app.easy_form(None, "Batch report", false).unwrap();
    assert_eq!(
        form.command_line(&["LOT 7".to_owned(), "partner".to_owned()])
            .unwrap(),
        "report batch \"LOT 7\" --for=partner"
    );
}

#[test]
fn every_page_of_the_menu_has_guidelines_with_steps_and_its_buttons() {
    let (mut app, _) = with_a_record_of_every_menu_register();
    let overview = app.page("guidelines", None).unwrap();
    assert_eq!(overview.tables[1].title, "Engineering practice");
    assert!(overview.tables[1].rows.len() >= 10);
    let listed = overview.tables[2].rows.len();
    let spc = overview.tables[2]
        .rows
        .iter()
        .find(|row| row.id == "spc")
        .unwrap();
    assert_eq!(spc.cells[1].plain(), "SPC Control Charts");
    let guide = app.page("guidelines", Some(&spc.id)).unwrap();
    assert_eq!(guide.title, "Guidelines: SPC Control Charts");
    assert_eq!(listed, crate::view_model::AVAILABLE_PAGES.len() - 1);
    let mut dump = String::new();
    for id in crate::view_model::AVAILABLE_PAGES {
        if id == "guidelines" {
            continue;
        }
        let page = app.page(id, None).unwrap();
        let guide = app.page("guidelines", Some(id)).unwrap();
        assert!(
            guide.title.starts_with("Guidelines: "),
            "{id}: {}",
            guide.title
        );
        assert!(!guide.tables[0].rows.is_empty(), "{id} has no steps");
        // Every button of the page is explained.
        let explained = guide.tables.get(1).map_or(0, |table| table.rows.len());
        assert!(explained >= page.actions.len(), "{id}");
        // A step that is clicked keeps the guidelines of the same page.
        let step = guide.tables[0].rows[0].id.clone();
        assert_eq!(app.page("guidelines", Some(&step)).unwrap(), guide, "{id}");
        for table in &guide.tables {
            for row in &table.rows {
                dump.push_str(&format!(
                    "{id} | {} | {}\n",
                    row.cells[0].plain(),
                    row.cells[1].plain()
                ));
            }
        }
    }
    // A page id that does not exist gives the list of all pages.
    assert_eq!(app.page("guidelines", Some("nowhere")).unwrap(), overview);
    if let Ok(file) = std::env::var("OPEN_EQMS_GUIDELINES_LOOK") {
        std::fs::write(file, dump).unwrap();
    }
}

#[test]
fn any_page_is_drawn_from_a_template_and_a_chart_can_be_kept() {
    let mut app = DemoApp::new();
    for (name, kind, amount, date) in [
        ("Scrap a", "internal_failure", 300, "2026-01-10"),
        ("Scrap b", "internal_failure", 100, "2026-01-20"),
        ("Return", "external_failure", 500, "2026-03-05"),
    ] {
        let register = crate::registers_model::register_of_slug("cost-entry").unwrap();
        let category = match register.fields.iter().find(|item| item.name == "category") {
            Some(item) => match item.kind {
                crate::registers_model::RegisterKind::Choice(values) => values
                    .iter()
                    .find(|value| **value == kind)
                    .copied()
                    .unwrap_or(values[if kind.starts_with('i') { 0 } else { 1 }]),
                _ => panic!("a category is a choice"),
            },
            None => panic!("a cost has a category"),
        };
        run_ok(
            &mut app,
            &format!(
                r#"add-record cost-entry "{name}" --category={category} --amount={amount} --date={date}"#
            ),
        );
    }
    let page_id = crate::registers_model::register_of_slug("cost-entry")
        .unwrap()
        .page;

    // The page itself leads to its charts.
    let page = app.page(page_id, None).unwrap();
    assert!(page
        .actions
        .iter()
        .any(|action| action.command == format!("page charts --select={page_id}")));

    // Drawn at once, with the templates that suit the page below.
    let first = app.page("charts", Some(page_id)).unwrap();
    assert_eq!(first.charts.len(), 1);
    let offered = &first.tables[0];
    for id in ["pareto", "trend", "histogram", "tree", "timeline"] {
        let key = format!("{page_id}_{id}");
        assert!(offered.rows.iter().any(|row| row.id == key), "{key}");
        let drawn = app.page("charts", Some(&key)).unwrap();
        assert_eq!(drawn.charts.len(), 1, "{key}: {:?}", drawn.findings);
    }

    // The form offers the columns of the page; what it makes is an ordinary command.
    let select = format!("{page_id}_total");
    let form = app.easy_form(Some(&select), "New chart", false).unwrap();
    let labels = form
        .fields()
        .iter()
        .map(|field| field.label.clone())
        .collect::<Vec<_>>();
    assert_eq!(labels, ["Name", "Template", "Group", "Value", "Second"]);
    let line = form
        .command_line(&["Cost by kind", "total", "Category", "Amount", ""].map(str::to_owned))
        .unwrap();
    run_ok(&mut app, &line);
    let saved = app.page("charts", None).unwrap();
    let id = saved.first_row().unwrap();
    assert_eq!(saved.tables[0].rows.len(), 1);
    assert_eq!(saved.charts[0].bars[0].values, [500.0, 400.0]);

    // A saved chart follows the records, and a past state shows it as it was.
    let before = app.history_last_position().to_string();
    run_ok(
        &mut app,
        r#"add-record cost-entry "Return b" --amount=1000 --date=2026-03-06"#,
    );
    let sum = |page: &crate::view_model::Page| page.charts[0].bars[0].values.iter().sum::<f64>();
    let now = app.page("charts", Some(&id)).unwrap();
    assert_eq!(sum(&now), 1900.0);
    let then = app.page_at("charts", Some(&id), Some(&before)).unwrap();
    assert_eq!(sum(&then), 900.0);

    // A correction to a column that is not there is said, not an error.
    run_ok(&mut app, &format!("set-record {id} --by=Colour"));
    let wrong = app.page("charts", Some(&id)).unwrap();
    assert!(wrong.charts.is_empty());
    assert!(wrong.findings[0]
        .title
        .contains("there is no column Colour"));

    // A box leads to its record, with the diagram still there.
    let tree = app
        .page("charts", Some(&format!("{page_id}_tree")))
        .unwrap();
    let graph = tree.charts[0].graph.clone().unwrap();
    let node = graph
        .nodes
        .iter()
        .find(|node| node.title == "Scrap a")
        .unwrap();
    let opened = app.page("charts", Some(&node.id)).unwrap();
    assert!(opened.charts[0].graph.is_some());
    assert!(opened.detail.unwrap().title.contains(node.shown_id()));
    assert!(opened
        .actions
        .iter()
        .any(|action| action.label == "Open the record"));

    // Every box of it can be clicked, also the ones that are no record.
    for node in &graph.nodes {
        app.page("charts", Some(&node.id)).unwrap();
    }

    // Report and text draw it too; what is neither is refused.
    let (_, pdf) = app
        .report("page", "charts", Some(&format!("{page_id}_pareto")))
        .unwrap();
    assert!(pdf.starts_with(b"%PDF-1.4"));
    assert!(run_ok(&mut app, &format!("page charts --select={page_id}_compare")).len() > 10);
    assert!(app.page("charts", Some("pareto")).unwrap().detail.is_some());
    assert!(app.page("charts", Some("q-9999")).is_err());
    assert!(app.page("charts", Some("charts_pareto")).is_err());
}

#[test]
fn every_page_that_can_be_a_source_is_drawn_or_says_why_not() {
    let (mut app, _) = with_a_record_of_every_menu_register();
    let mut drawn = 0;
    for source in crate::chart_templates::SOURCES {
        let page = app
            .page("charts", Some(source))
            .unwrap_or_else(|error| panic!("{source}: {error}"));
        assert!(
            !page.charts.is_empty() || !page.findings.is_empty(),
            "{source} shows nothing and does not say why"
        );
        drawn += page.charts.len();
        let form = app.chart_form(Some(source));
        assert!(form.is_ok() || page.charts.is_empty(), "{source}");
    }
    assert!(drawn > 100, "only {drawn} pages were drawn");
}

#[test]
fn project_documents_are_made_from_the_records_into_a_folder_per_phase() {
    let documents = DemoApp::project_document_files();
    let (mut app, lines) = with_a_record_of_every_menu_register();
    for line in &lines {
        let _ = run_line(&mut app, line);
    }
    let folder = std::env::temp_dir().join(format!("open-eqms-docs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let name = folder.to_string_lossy().into_owned();
    let plain = |row: &crate::view_model::TableRow| {
        row.cells
            .iter()
            .map(|cell| cell.plain())
            .collect::<Vec<_>>()
    };

    // The page lists every document as not made, and each can be picked to show what it holds.
    let page = app.page("projectdocs", None).unwrap();
    assert_eq!(page.tables[0].rows.len(), documents.len());
    assert!(page.tables[0]
        .rows
        .iter()
        .all(|row| plain(row).contains(&"[not made]".to_owned())));
    for (id, _) in &documents {
        let picked = app.page("projectdocs", Some(id)).unwrap();
        assert!(picked.detail.is_some(), "{id}");
        assert!(picked.tables.len() > 1, "{id} shows what it holds");
    }

    // Making them writes a text or a register and a PDF for each, in the folder of its phase.
    let said = run_line(&mut app, &format!("make-documents --folder={name}"));
    assert_eq!(said.exit_code, 0, "{}", said.stderr);
    for (id, file) in &documents {
        let main = folder.join(file);
        let text = std::fs::read_to_string(&main).unwrap();
        assert!(!text.is_empty(), "{id}");
        let pdf = std::fs::read(main.with_extension("pdf")).unwrap();
        assert!(pdf.starts_with(b"%PDF"), "{id}");
    }
    let register = std::fs::read_to_string(
        folder
            .join("01_APQP_Planning")
            .join("Requirements_Register.csv"),
    )
    .unwrap();
    assert!(register.starts_with("\u{feff}ID,Requirement,Priority"));

    let index = std::fs::read_to_string(folder.join("Document_Index.csv")).unwrap();
    assert_eq!(index.lines().count(), documents.len() + 1);
    let links = std::fs::read_to_string(folder.join("Document_Records.csv")).unwrap();
    assert!(links.starts_with("\u{feff}Document,Table,Record"));
    assert!(links.lines().count() > 5, "{links}");
    assert!(
        links.lines().skip(1).all(|line| line
            .rsplit(',')
            .next()
            .is_some_and(|record| record.starts_with("q-"))),
        "{links}"
    );
    assert!(index.contains("dfmea,02_APQP_Product_Design,Design FMEA,DFMEA.md,dfmea,"));

    // Now they are up to date, and making one again gives the same file.
    let page = app.page("projectdocs", None).unwrap();
    assert!(page.tables[0]
        .rows
        .iter()
        .all(|row| plain(row).contains(&"[up to date]".to_owned())));
    let dfmea = folder.join("02_APQP_Product_Design").join("DFMEA.md");
    let before = std::fs::read(&dfmea).unwrap();
    run_ok(&mut app, "make-documents dfmea");
    assert_eq!(before, std::fs::read(&dfmea).unwrap());

    // A document that is not one is refused; a file that differs from the records is out of date.
    assert_ne!(run_line(&mut app, "make-documents nothing").exit_code, 0);
    std::fs::write(
        folder
            .join("01_APQP_Planning")
            .join("Requirements_Register.csv"),
        "old",
    )
    .unwrap();
    let page = app.page("projectdocs", None).unwrap();
    assert!(page.tables[0]
        .rows
        .iter()
        .any(|row| plain(row).contains(&"[out of date]".to_owned())));
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_supplier_package_hands_over_the_plans_and_asks_the_ppap_elements_back() {
    let mut app = DemoApp::new();
    assert_ne!(
        run_line(&mut app, "make-supplier-package q-9999").exit_code,
        0,
        "no submission yet"
    );
    run_ok(
        &mut app,
        "add-ppap-part P-100 --name=Housing --customer=Customer-A --supplier=Supplier-A",
    );
    let part = app.package_targets().unwrap();
    assert!(
        part.is_empty(),
        "a part without a submission has no package"
    );
    let page = app.page("ppap", None).unwrap();
    let part_id = page
        .tables
        .iter()
        .find(|t| t.title == "Parts")
        .unwrap()
        .rows[0]
        .id
        .clone();
    run_ok(
        &mut app,
        &format!(
            "add-ppap-submission {part_id} --level=3 --revision=A --reason=\"Initial submission\""
        ),
    );
    let targets = app.package_targets().unwrap();
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].supplier, "Supplier-A");
    assert_eq!(targets[0].level, "3");

    // The page of the documents lists the package, and a pick of it offers the command.
    let page = app
        .page("projectdocs", Some(&targets[0].submission))
        .unwrap();
    assert!(page
        .tables
        .iter()
        .any(|table| table.title.starts_with("Packages for suppliers")));
    assert!(
        page.actions
            .iter()
            .any(|action| action.command
                == format!("make-supplier-package {}", targets[0].submission))
    );

    let folder = std::env::temp_dir().join(format!("open-eqms-package-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let name = folder.to_string_lossy().into_owned();
    // A part names its latest submission as well as the submission itself.
    let said = run_ok(
        &mut app,
        &format!("make-supplier-package {part_id} --folder={name}"),
    );
    assert!(said.contains("Supplier-A"), "{said}");
    for file in [
        "Cover_Note.md",
        "Made_For.txt",
        "Handover_List.csv",
        "Return_List.csv",
        "01_APQP_Planning/Requirements_Register.csv",
        "01_APQP_Planning/Requirements_Register.pdf",
        "02_APQP_Product_Design/Drawing_List.csv",
        "03_APQP_Process_Design/Control_Plan.csv",
        "03_APQP_Process_Design/Control_Plan.pdf",
        "04_APQP_Validation/Test_Plans.csv",
    ] {
        assert!(folder.join(file).is_file(), "{file}");
    }
    // The documents of the design stay with the maker; the supplier does not get the FMEA of it.
    assert!(!folder
        .join("02_APQP_Product_Design")
        .join("DFMEA.md")
        .exists());
    let back = std::fs::read_to_string(folder.join("Return_List.csv")).unwrap();
    assert_eq!(back.lines().count(), 19, "{back}");
    let note = std::fs::read_to_string(folder.join("Cover_Note.md")).unwrap();
    assert!(note.contains("level 3"), "{note}");
    assert!(note.contains("P-100 Housing"), "{note}");
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn ppap_documents_are_made_for_the_level_from_the_records_and_the_files_given() {
    let (mut app, lines) = with_a_record_of_every_menu_register();
    for line in &lines {
        let _ = run_line(&mut app, line);
    }
    run_ok(
        &mut app,
        "add-ppap-part P-100 --name=Housing --customer=Customer-A --supplier=Supplier-A",
    );
    let page = app.page("ppap", None).unwrap();
    let part = page
        .tables
        .iter()
        .find(|t| t.title == "Parts")
        .unwrap()
        .rows[0]
        .id
        .clone();
    run_ok(
        &mut app,
        &format!(
            "add-ppap-submission {part} --level=3 --revision=A --reason=\"Initial submission\""
        ),
    );
    let submission = app.package_targets().unwrap()[0].submission.clone();
    let page = app.page("ppap", Some(&submission)).unwrap();
    let elements = page
        .tables
        .iter()
        .find(|t| t.title.starts_with("The 18 elements"))
        .unwrap();
    let element = |number: &str| {
        elements
            .rows
            .iter()
            .find(|row| row.cells[1].plain() == number)
            .unwrap()
            .id
            .clone()
    };

    // A document of a supplier, given for element 3, and element 13 set as not applicable.
    let folder = std::env::temp_dir().join(format!("open-eqms-ppap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let given = folder.join("approval.pdf");
    std::fs::write(&given, b"%PDF-1.4 given").unwrap();
    run_ok(
        &mut app,
        &format!(
            "set-ppap-element {} --file={}",
            element("3"),
            given.display()
        ),
    );
    run_ok(
        &mut app,
        &format!("set-ppap-element {} --status=not_applicable", element("13")),
    );

    let out = folder.join("made");
    let said = run_ok(
        &mut app,
        &format!("make-ppap {part} --folder={}", out.display()),
    );
    assert!(said.contains("level 3"), "{said}");
    // Made from the records, with a PDF each; at level 3 these are submitted to the customer.
    for file in [
        "Submit_to_customer/07_Control_Plan.md",
        "Submit_to_customer/07_Control_Plan.pdf",
        "Submit_to_customer/04_Design_FMEA_DFMEA.pdf",
        "Submit_to_customer/06_Process_FMEA_PFMEA.pdf",
        "Submit_to_customer/08_Measurement_System_Analysis_MSA_Studies.pdf",
        "Submit_to_customer/18_Part_Submission_Warrant_PSW.pdf",
        "Submit_to_customer/18_Part_Submission_Warrant_PSW.md",
        "Provided/03_approval.pdf",
        "PPAP_Index.csv",
        "Made_For.txt",
        &format!("PPAP_{submission}_Binder.pdf"),
    ] {
        assert!(out.join(file).is_file(), "{file}\n{said}");
    }
    // What was given is copied as it is; what is not applicable has no document.
    assert_eq!(
        std::fs::read(out.join("Provided/03_approval.pdf")).unwrap(),
        b"%PDF-1.4 given"
    );
    assert!(!out
        .join("Submit_to_customer/13_Appearance_Approval_Report_AAR.pdf")
        .exists());
    let index = std::fs::read_to_string(out.join("PPAP_Index.csv")).unwrap();
    assert_eq!(index.lines().count(), 19, "{index}");
    assert!(index.contains("not applicable"), "{index}");
    assert!(index.contains("a document given for it"), "{index}");
    let binder = std::fs::read(out.join(format!("PPAP_{submission}_Binder.pdf"))).unwrap();
    assert!(binder.starts_with(b"%PDF"));
    // The same on the page: the picked submission offers the command, and so does PPAP.
    let ppap = app.page("ppap", Some(&submission)).unwrap();
    assert!(ppap
        .actions
        .iter()
        .any(|action| action.command == format!("make-ppap {submission}")));
    // A file that is not there is told, and nothing is invented for it.
    run_ok(
        &mut app,
        &format!(
            "set-ppap-element {} --file={}",
            element("3"),
            folder.join("gone.pdf").display()
        ),
    );
    let said = run_ok(
        &mut app,
        &format!("make-ppap {submission} --folder={}", out.display()),
    );
    assert!(said.contains("was not found"), "{said}");
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn official_forms_carry_the_document_control_block_read_from_the_records() {
    let path = temp_journal_path("forms");
    let _ = std::fs::remove_file(&path);
    let journal = journal::Journal::at(path.clone());
    let mut app = DemoApp::new();
    let run = |app: &mut DemoApp, line: &str| {
        let mut args = cli::split_command_line(line).unwrap();
        if cli::is_sent_out(&args) {
            args.push("--for=owner".to_owned());
        }
        let recorded = session::run_recorded(app, &journal, &args);
        assert!(recorded.journal_error.is_none(), "{line}");
        assert_eq!(
            recorded.output.exit_code, 0,
            "{line}: {}{}",
            recorded.output.stdout, recorded.output.stderr
        );
        recorded.output.stdout
    };
    let folder =
        std::env::temp_dir().join(format!("open-eqms-official-forms-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let name = folder.to_string_lossy().into_owned();
    let dfmea = folder.join("02_APQP_Product_Design").join("DFMEA.md");

    // Before any record: the block says what is missing, and the form has its code.
    run(&mut app, &format!("make-documents dfmea --folder={name}"));
    let text = std::fs::read_to_string(&dfmea).unwrap();
    assert!(text.contains("| Form | FRM-PD-08 |"), "{text}");
    assert!(
        text.contains("| QMS process | Product design and development |"),
        "{text}"
    );
    assert!(text.contains("not registered"), "{text}");
    let page = app.page("projectdocs", None).unwrap();
    assert!(page.actions.iter().any(|a| a.command == "register-forms"));

    // The forms are registered as controlled documents, each a recorded command.
    let said = run(&mut app, "register-forms");
    assert!(said.contains("registered 46 of 46"), "{said}");
    let lines = journal.load().unwrap();
    assert_eq!(
        lines
            .iter()
            .filter(|l| l[0] == "add-record" && l[1] == "document")
            .count(),
        46
    );
    assert!(!lines.iter().any(|l| l[0] == "register-forms"));
    assert!(run(&mut app, "register-forms").contains("registered 0 of 0"));
    let page = app.page("projectdocs", None).unwrap();
    assert!(!page.actions.iter().any(|a| a.command == "register-forms"));

    // Issue, revise and approve it by records: the block follows.
    let documents = app.page("documents", None).unwrap();
    let table = &documents.tables[0];
    let code = table.columns.iter().position(|c| c == "Code").unwrap();
    let id = table
        .rows
        .iter()
        .find(|row| row.cells[code].plain() == "FRM-PD-08")
        .unwrap()
        .id
        .clone();
    run(
        &mut app,
        &format!("set-record {id} --owner=Person-B --revision=B --process=\"Design of housings\""),
    );
    run(&mut app, &format!("add-record document-revision \"Revision B\" --document={id} --revision=A --date=2026-03-01 --author=Person-A --reason=\"First issue\""));
    run(&mut app, &format!("add-record document-revision \"Revision B\" --document={id} --revision=B --date=2026-06-15 --author=Person-A --reason=\"Actions added\""));
    run(&mut app, &format!("add-record approval \"Approval\" --document={id} --step=review --person=Person-D --date=2026-06-16 --outcome=approved"));
    run(&mut app, &format!("add-record approval \"Approval\" --document={id} --step=approval --person=Person-C --date=2026-06-17 --outcome=approved"));
    run(&mut app, &format!("make-documents dfmea --folder={name}"));
    let text = std::fs::read_to_string(&dfmea).unwrap();
    for line in [
        "| Form | FRM-PD-08 |",
        "| Revision | B |",
        "| Issue date | 2026-03-01 |",
        "| Revision date | 2026-06-15 |",
        "| Issued by | Person-B |",
        "| Reviewed by | Person-D, 2026-06-16 |",
        "| Approved by | Person-C, 2026-06-17 |",
        "| Status | draft |",
        "| Classification | not classified |",
        "| QMS process | Design of housings |",
    ] {
        assert!(text.contains(line), "{line}\n{text}");
    }
    // The same block is in the PDF of the document and in the index of the set.
    assert!(std::fs::read(dfmea.with_extension("pdf"))
        .unwrap()
        .starts_with(b"%PDF"));
    run(&mut app, &format!("make-documents --folder={name}"));
    let index = std::fs::read_to_string(folder.join("Document_Index.csv")).unwrap();
    assert!(index.contains("FRM-PD-08,B,draft"), "{index}");

    // Replaying the journal gives the same block: nothing came from the clock.
    let mut again = DemoApp::new();
    session::replay_journal(&mut again, &journal).unwrap();
    again
        .sending_to("owner", |app| app.make_documents(&name, Some("dfmea")))
        .unwrap();
    assert_eq!(text, std::fs::read_to_string(&dfmea).unwrap());
    let _ = std::fs::remove_dir_all(&folder);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_ppap_submission_is_approved_only_when_its_documents_are_there() {
    let path = temp_journal_path("approval");
    let _ = std::fs::remove_file(&path);
    let journal = journal::Journal::at(path.clone());
    let mut app = DemoApp::new();
    let run = |app: &mut DemoApp, line: &str| {
        let args = cli::split_command_line(line).unwrap();
        let recorded = session::run_recorded(app, &journal, &args);
        (
            recorded.output.exit_code,
            format!("{}{}", recorded.output.stdout, recorded.output.stderr),
        )
    };
    assert_eq!(run(&mut app, "add-ppap-part P-100 --name=Housing").0, 0);
    let page = app.page("ppap", None).unwrap();
    let part = page
        .tables
        .iter()
        .find(|t| t.title == "Parts")
        .unwrap()
        .rows[0]
        .id
        .clone();
    assert_eq!(
        run(
            &mut app,
            &format!(
                "add-ppap-submission {part} --level=3 --revision=A --reason=\"Initial submission\""
            )
        )
        .0,
        0
    );
    let submission = app.package_targets().unwrap()[0].submission.clone();

    // Made from the records are the design records, the FMEAs and the warrant; the approval of
    // the customer and the appearance report are not, so they lack.
    let lacking = app.ppap_lacking(&submission);
    assert_eq!(lacking.len(), 2, "{lacking:?}");
    let (code, said) = run(&mut app, &format!("set-ppap-result {submission} approved"));
    assert_ne!(code, 0);
    assert!(
        said.contains("cannot be approved") && said.contains("Customer Engineering Approval"),
        "{said}"
    );
    assert!(
        !journal
            .load()
            .unwrap()
            .iter()
            .any(|l| l[0] == "set-ppap-result"),
        "a refused command is not recorded"
    );

    // Interim is allowed; with the two documents given the approval is.
    assert_eq!(
        run(&mut app, &format!("set-ppap-result {submission} interim")).0,
        0
    );
    let page = app.page("ppap", Some(&submission)).unwrap();
    let elements = page
        .tables
        .iter()
        .find(|t| t.title.starts_with("The 18 elements"))
        .unwrap();
    for number in ["3", "13"] {
        let id = elements
            .rows
            .iter()
            .find(|r| r.cells[1].plain() == number)
            .unwrap()
            .id
            .clone();
        assert_eq!(
            run(
                &mut app,
                &format!("set-ppap-element {id} --file=given-{number}.pdf")
            )
            .0,
            0
        );
    }
    assert!(app.ppap_lacking(&submission).is_empty());
    assert_eq!(
        run(&mut app, &format!("set-ppap-result {submission} approved")).0,
        0
    );

    // A journal written before the rule still replays: the rule is of what is entered now.
    let mut again = DemoApp::new();
    session::replay_journal(&mut again, &journal).unwrap();
    assert!(again.ppap_lacking(&submission).is_empty());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_released_document_is_revised_and_not_corrected() {
    let path = temp_journal_path("released");
    let _ = std::fs::remove_file(&path);
    let journal = journal::Journal::at(path.clone());
    let mut app = DemoApp::new();
    let run = |app: &mut DemoApp, line: &str| {
        let args = cli::split_command_line(line).unwrap();
        let recorded = session::run_recorded(app, &journal, &args);
        (
            recorded.output.exit_code,
            format!("{}{}", recorded.output.stdout, recorded.output.stderr),
        )
    };
    assert_eq!(run(&mut app, "register-forms").0, 0);
    let documents = app.page("documents", None).unwrap();
    let id = documents.tables[0].rows[0].id.clone();

    // In draft it is corrected as any record.
    assert_eq!(
        run(&mut app, &format!("set-record {id} --owner=Person-A")).0,
        0
    );
    // Released, it is not.
    assert_eq!(
        run(&mut app, &format!("set-record-status {id} released")).0,
        0
    );
    let (code, said) = run(&mut app, &format!("set-record {id} --owner=Person-B"));
    assert_ne!(code, 0);
    assert!(
        said.contains("is released") && said.contains("in_review"),
        "{said}"
    );
    assert!(!journal
        .load()
        .unwrap()
        .iter()
        .any(|l| l[0] == "set-record" && l.contains(&"--owner=Person-B".to_owned())));
    // Other records are not touched by the rule.
    let others = documents.tables[0].rows[1].id.clone();
    assert_eq!(
        run(&mut app, &format!("set-record {others} --owner=Person-C")).0,
        0
    );
    // Revised: back in review, corrected, released again.
    assert_eq!(
        run(&mut app, &format!("set-record-status {id} in_review")).0,
        0
    );
    assert_eq!(
        run(&mut app, &format!("set-record {id} --owner=Person-B")).0,
        0
    );
    assert_eq!(
        run(&mut app, &format!("set-record-status {id} released")).0,
        0
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn the_documents_of_a_part_hold_only_the_records_linked_to_it() {
    let path = temp_journal_path("scope");
    let _ = std::fs::remove_file(&path);
    let journal = journal::Journal::at(path.clone());
    let mut app = DemoApp::new();
    let run = |app: &mut DemoApp, line: &str| {
        let mut args = cli::split_command_line(line).unwrap();
        if cli::is_sent_out(&args) {
            args.push("--for=owner".to_owned());
        }
        let recorded = session::run_recorded(app, &journal, &args);
        (
            recorded.output.exit_code,
            format!("{}{}", recorded.output.stdout, recorded.output.stderr),
        )
    };
    for line in [
        "add-requirement \"Housing wall thickness 3 mm\"",
        "add-requirement \"Lid snap force 20 N\"",
        "add-ppap-part P-1 --name=Housing",
        "add-ppap-part P-2 --name=Lid",
    ] {
        assert_eq!(run(&mut app, line).0, 0, "{line}");
    }
    let requirements = app.page("requirements", None).unwrap();
    let first = requirements.tables[0].rows[0].id.clone();
    let page = app.page("ppap", None).unwrap();
    let parts = &page
        .tables
        .iter()
        .find(|t| t.title == "Parts")
        .unwrap()
        .rows;
    let (housing, lid) = (parts[0].id.clone(), parts[1].id.clone());
    for part in [&housing, &lid] {
        let line = format!(
            "add-ppap-submission {part} --level=3 --revision=A --reason=\"Initial submission\""
        );
        assert_eq!(run(&mut app, &line).0, 0);
    }

    // Nothing linked: the records of the whole project, and it is said.
    let folder = std::env::temp_dir().join(format!("open-eqms-scope-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let target = |name: &str| folder.join(name).to_string_lossy().into_owned();
    let (code, said) = run(
        &mut app,
        &format!("make-ppap P-1 --folder={}", target("all")),
    );
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("no record is linked"), "{said}");
    let file = "Submit_to_customer/17_Records_of_Compliance_with_Customer_Specific_Requirements.md";
    let all = std::fs::read_to_string(folder.join("all").join(file)).unwrap();
    assert!(
        all.contains("Housing wall thickness") && all.contains("Lid snap force"),
        "{all}"
    );

    // One requirement linked to the housing: its documents hold it, and not the lid's.
    let (code, said) = run(&mut app, &format!("link-part P-1 {first}"));
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("linked 1 of 1"), "{said}");
    assert!(
        run(&mut app, &format!("link-part P-1 {first}"))
            .1
            .contains("linked 0 of 0"),
        "twice"
    );
    let (code, said) = run(
        &mut app,
        &format!("make-ppap P-1 --folder={}", target("one")),
    );
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("only the records of the part"), "{said}");
    let one = std::fs::read_to_string(folder.join("one").join(file)).unwrap();
    assert!(one.contains("Housing wall thickness"), "{one}");
    assert!(!one.contains("Lid snap force"), "{one}");

    // The other part has no link, so it still gets everything; a scope does not outlive its command.
    let (_, said) = run(
        &mut app,
        &format!("make-ppap P-2 --folder={}", target("lid")),
    );
    assert!(said.contains("no record is linked"), "{said}");
    let page = app.page("projectdocs", None).unwrap();
    assert!(!page.tables.is_empty());
    assert!(
        run(&mut app, "link-part P-9 q-0001").0 != 0,
        "an unknown part"
    );

    // Links are records: a replay of the journal gives the same scope.
    let mut again = DemoApp::new();
    session::replay_journal(&mut again, &journal).unwrap();
    again
        .sending_to("owner", |app| {
            app.make_ppap("P-1", Some(&target("replayed")))
        })
        .unwrap();
    assert_eq!(
        std::fs::read_to_string(folder.join("replayed").join(file)).unwrap(),
        one
    );
    let _ = std::fs::remove_dir_all(&folder);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn the_file_of_a_medical_device_is_made_from_the_records_as_official_forms() {
    let (mut app, _) = with_a_record_of_every_menu_register();
    let folder = std::env::temp_dir().join(format!("open-eqms-medical-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let out = folder.to_string_lossy().into_owned();
    let said = run_ok(&mut app, &format!("make-medical-file --folder={out}"));
    assert!(
        said.contains("12 documents of the medical device file"),
        "{said}"
    );
    assert!(said.contains("FRM-MD-04 Risk_Management_File.md"), "{said}");
    let made_for = std::fs::read_to_string(folder.join("Made_For.txt")).unwrap();
    assert!(made_for.starts_with("Made for: owner"), "{made_for}");

    let risk = std::fs::read_to_string(folder.join("Risk_Management_File.md")).unwrap();
    assert!(risk.contains("| Form | FRM-MD-04 |"), "{risk}");
    assert!(risk.contains("| QMS process | Risk management |"), "{risk}");
    assert!(risk.contains("ISO 14971"), "{risk}");
    let pdf = std::fs::read(folder.join("Risk_Management_File.pdf")).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    let index = std::fs::read_to_string(folder.join("Medical_Index.csv")).unwrap();
    assert_eq!(index.lines().count(), 13, "{index}");
    assert!(folder.join("Device_Master_Record.md").exists());
    assert!(folder.join("Equipment_and_Measuring_Devices.pdf").exists());

    // The page shows them, and the same files made again are the same.
    app.sending_to("owner", |app| app.make_medical_file(Some(&out)))
        .unwrap();
    let again = std::fs::read_to_string(folder.join("Risk_Management_File.md")).unwrap();
    assert_eq!(again, risk);
    let page = app.page("projectdocs", None).unwrap();
    let table = page
        .tables
        .iter()
        .find(|t| t.title.starts_with("Medical device file"))
        .unwrap();
    assert_eq!(table.rows.len(), 12);
    assert!(page
        .actions
        .iter()
        .any(|a| a.command == "make-medical-file"));
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_page_is_shown_in_a_layout_and_a_view_of_it_is_saved() {
    let (mut app, _) = with_a_record_of_every_menu_register();
    // A page offers the layouts, the page of the layouts lists what suits its table.
    let projects = app.page("projects", None).unwrap();
    assert!(projects
        .actions
        .iter()
        .any(|a| a.command == "page layouts --select=projects"));
    let gallery = app.page("layouts", Some("projects")).unwrap();
    assert!(
        gallery.kpis.iter().any(|k| k.label == "Records"),
        "{:?}",
        gallery.kpis
    );
    let offered = gallery.tables.last().unwrap();
    assert!(
        offered.title.starts_with("What can be shown of"),
        "{}",
        offered.title
    );
    assert!(offered.rows.iter().any(|r| r.id == "projects_cards"));

    // Cards, a sheet and a checklist of the same records.
    let cards = app.page("layouts", Some("projects_cards")).unwrap();
    assert!(
        cards.tables.iter().any(|t| t.title.starts_with("Card ")),
        "{:?}",
        cards.tables.iter().map(|t| &t.title).collect::<Vec<_>>()
    );
    let sheet = app.page("layouts", Some("projects_sheet")).unwrap();
    assert!(sheet.tables.iter().any(|t| t.title.starts_with("Record ")));
    assert!(app
        .page("layouts", Some("projects_checklist"))
        .unwrap()
        .tables
        .iter()
        .any(|t| t.title.starts_with("Checklist")));
    assert!(app.page("layouts", Some("projects_nope")).is_err());
    assert!(app.page("layouts", Some("home")).is_err());

    // A view is saved with its filter, and laid out anew from the records.
    let before = app.page("layouts", None).unwrap().tables[0].rows.len();
    run_ok(&mut app, "add-record view \"Active projects\" --template=list --source=projects --filter_column=Status --filter_value=planned");
    let page = app.page("layouts", None).unwrap();
    assert_eq!(page.tables[0].title, "Saved views");
    assert_eq!(page.tables[0].rows.len(), before + 1);
    let saved = page.tables[0].rows[before].id.clone();
    let shown = app.page("layouts", Some(&saved)).unwrap();
    assert!(
        shown.tables.iter().any(|t| t.columns == ["Line"]),
        "{:?}",
        shown.tables.iter().map(|t| &t.title).collect::<Vec<_>>()
    );
    // A filter of a column that is not there is said, not hidden.
    run_ok(&mut app, "add-record view Broken --template=list --source=projects --filter_column=Nope --filter_value=x");
    let broken = app.page("layouts", None).unwrap().tables[0].rows[before + 1]
        .id
        .clone();
    let said = app.page("layouts", Some(&broken)).unwrap();
    assert!(
        said.findings
            .iter()
            .any(|f| f.title.contains("there is no column Nope")),
        "{:?}",
        said.findings
    );
    // A layout is text and so a PDF of the page too.
    assert!(crate::view_model::render_text(&shown).contains("Active projects"));
}

#[test]
fn a_report_is_traced_to_its_records_and_found_again_from_them() {
    let directory = std::env::temp_dir().join(format!("open-eqms-trace-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let journal = journal::Journal::at(directory.join("state.journal"));
    let file = directory.join("home.pdf").to_string_lossy().into_owned();
    let mut app = DemoApp::new();
    let run = |app: &mut DemoApp, line: &str| session::run_line(app, &journal, line);
    run(&mut app, "register-asset");
    let (said, _) = run(
        &mut app,
        &format!("report page home --file={file} --for=owner"),
    );
    assert!(said.contains("wrote the report"), "{said}");
    // The foot of the file says what it was made from.
    let bytes = std::fs::read(&file).unwrap();
    let text = crate::documents::extract_bytes("pdf", &bytes)
        .unwrap()
        .text();
    let (source, position, check) = crate::pdf::read_trace(&text).expect("a trace in the foot");
    assert_eq!(source, "report page :: home :: - :: --for=owner");
    assert_eq!(position, app.history_last_position());
    assert_eq!(check.len(), 16);
    // The same records give the same file, check and all.
    let (_, again) = app
        .sending_to("owner", |app| app.report("page", "home", None))
        .unwrap();
    assert_eq!(again, bytes);

    let (said, _) = run(&mut app, &format!("verify-report {file}"));
    assert!(said.contains("identical, byte for byte"), "{said}");
    assert!(!said.contains("have changed since"), "{said}");

    // After more is recorded the old file is still found, from the records of its moment.
    run(&mut app, "register-asset");
    let (said, _) = run(&mut app, &format!("verify-report {file}"));
    assert!(said.contains("identical, byte for byte"), "{said}");
    assert!(said.contains("have changed since"), "{said}");

    // A file that was altered is not the report.
    let mut changed = bytes.clone();
    let at = changed
        .windows(check.len())
        .position(|window| window == check.as_bytes())
        .unwrap();
    changed[at] = if changed[at] == b'0' { b'1' } else { b'0' };
    std::fs::write(&file, &changed).unwrap();
    let (said, _) = run(&mut app, &format!("verify-report {file}"));
    assert!(
        said.contains("DIFFERENT") || said.contains("cannot"),
        "{said}"
    );

    // A file without a trace says so.
    let plain = directory.join("plain.pdf").to_string_lossy().into_owned();
    let mut doc = crate::pdf::Document::new("Plain");
    doc.title("Plain");
    std::fs::write(&plain, doc.finish()).unwrap();
    let (said, _) = run(&mut app, &format!("verify-report {plain}"));
    assert!(said.contains("carries no trace"), "{said}");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_made_document_is_traced_and_found_again_from_its_records() {
    let directory =
        std::env::temp_dir().join(format!("open-eqms-trace-docs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let journal = journal::Journal::at(directory.join("state.journal"));
    let mut app = DemoApp::new();
    let run = |app: &mut DemoApp, line: &str| session::run_line(app, &journal, line).0;
    run(&mut app, "register-asset");
    let folder = directory.join("documents").to_string_lossy().into_owned();
    let said = run(
        &mut app,
        &format!("make-documents dfmea --folder={folder} --for=owner"),
    );
    assert!(said.contains("DFMEA"), "{said}");
    let pdf = directory
        .join("documents")
        .join("02_APQP_Product_Design")
        .join("DFMEA.pdf");
    let bytes = std::fs::read(&pdf).unwrap();
    let text = crate::documents::extract_bytes("pdf", &bytes)
        .unwrap()
        .text();
    let (source, position, _) = crate::pdf::read_trace(&text).expect("a trace in the foot");
    assert_eq!(source, "make :: make-documents :: dfmea :: --for=owner");
    assert_eq!(position, app.history_last_position());
    // More is recorded, and the document is still found from the records of its moment.
    run(&mut app, "register-asset");
    let said = run(&mut app, &format!("verify-report {}", pdf.display()));
    assert!(said.contains("identical, byte for byte"), "{said}");
    assert!(said.contains("have changed since"), "{said}");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_page_is_worked_out_with_a_method_and_a_run_is_saved_and_traced_to_its_records() {
    let mut app = DemoApp::new();
    for (name, category, amount) in [
        ("Scrap of week 1", "internal_failure", 900),
        ("Scrap of week 2", "internal_failure", 700),
        ("Return of a lot", "external_failure", 5000),
        ("Final check", "appraisal", 300),
        ("Training", "prevention", 100),
    ] {
        run_ok(
            &mut app,
            &format!("add-record cost-entry \"{name}\" --date=2026-12-01 --category={category} --amount={amount}"),
        );
    }
    let costs = app.page("costs", None).unwrap();
    assert!(costs
        .actions
        .iter()
        .any(|a| a.command == "page analyses --select=costs"));
    // What suits the table is listed, and a method gives figures, a table and the records.
    let gallery = app.page("analyses", Some("costs")).unwrap();
    let offered = gallery.tables.last().unwrap();
    assert!(offered.title.starts_with("What can be worked out of"));
    assert!(
        offered.rows.iter().any(|r| r.id == "costs_pareto"),
        "{:?}",
        offered.rows.iter().map(|r| &r.id).collect::<Vec<_>>()
    );
    let pareto = app.page("analyses", Some("costs_pareto")).unwrap();
    assert!(
        pareto.kpis.iter().any(|k| k.label == "Total"),
        "{:?}",
        pareto.kpis
    );
    let behind = pareto
        .tables
        .iter()
        .find(|t| t.title.starts_with("Records behind this"))
        .expect("the records the figures are worked out from");
    assert_eq!(behind.rows.len(), 5);
    assert!(matches!(
        behind.rows[0].cells[0],
        crate::view_model::Cell::Link(_)
    ));
    assert!(app.page("analyses", Some("costs_nope")).is_err());
    assert!(app.page("analyses", Some("home")).is_err());

    // A saved run keeps its columns and is worked out anew.
    let before = app
        .page("analyses", None)
        .unwrap()
        .tables
        .iter()
        .find(|t| t.title == "Saved runs")
        .unwrap()
        .rows
        .len();
    run_ok(
        &mut app,
        "add-record method-run \"Cost by category\" --method=pareto --source=costs --group=Category --value=Amount",
    );
    let page = app.page("analyses", None).unwrap();
    let runs = page
        .tables
        .iter()
        .find(|t| t.title == "Saved runs")
        .unwrap();
    assert_eq!(runs.rows.len(), before + 1);
    let saved = runs.rows[before].id.clone();
    let worked = app.page("analyses", Some(&saved)).unwrap();
    let table = worked
        .tables
        .iter()
        .find(|t| t.title.starts_with("Pareto of"))
        .expect("a pareto");
    // The return of a lot is more than all the rest: the first category and class A.
    assert_eq!(table.rows[0].cells[0].plain(), "external failure");
    assert_eq!(table.rows[0].cells[4].plain(), "A");
    // A column that is not there is said, not hidden.
    run_ok(
        &mut app,
        "add-record method-run Broken --method=pareto --source=costs --group=Nope",
    );
    let broken = app
        .page("analyses", None)
        .unwrap()
        .tables
        .iter()
        .find(|t| t.title == "Saved runs")
        .unwrap()
        .rows[before + 1]
        .id
        .clone();
    let said = app.page("analyses", Some(&broken)).unwrap();
    assert!(
        said.findings
            .iter()
            .any(|f| f.title.contains("there is no column Nope")),
        "{:?}",
        said.findings
    );
    // The PDF of the result names the page it is traced to, so it can be found again.
    let (_, pdf) = app
        .report("page", "analyses", Some("costs_pareto"))
        .unwrap();
    let text = crate::documents::extract_bytes("pdf", &pdf).unwrap().text();
    let (source, _, _) = crate::pdf::read_trace(&text).unwrap();
    assert_eq!(source, "report page :: analyses :: costs_pareto");
}

#[test]
fn a_software_program_is_chosen_by_the_person_started_from_a_button_and_not_added_by_an_ai() {
    let directory = std::env::temp_dir().join(format!("open-eqms-program-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let journal = journal::Journal::at(directory.join("state.journal"));
    let mut app = DemoApp::new();
    let run = |app: &mut DemoApp, line: &str| session::run_line(app, &journal, line);

    // Nothing is chosen yet: the page says how, and starting a program is refused in words.
    let page = app.page("software", None).unwrap();
    assert_eq!(page.title, "Software");
    assert!(page
        .actions
        .iter()
        .all(|one| !one.command.starts_with("software-open")));
    let (said, fine) = run(&mut app, "software-open Nothing");
    assert!(
        !fine && said.contains("is not a software program of the register"),
        "{said}"
    );

    // A program that is not at its path is refused, and the page says which one.
    let (_, fine) = run(&mut app, "add-record software Gone --path=/no/such/cad.exe");
    assert!(fine);
    let (said, fine) = run(&mut app, "software-open Gone");
    assert!(
        !fine && said.contains("is not at /no/such/cad.exe"),
        "{said}"
    );
    let page = app.page("software", None).unwrap();
    assert!(page
        .findings
        .iter()
        .any(|finding| finding.items.iter().any(|item| item.contains("Gone"))));

    // A program that is there is started, and the page offers a button for it.
    let program = if cfg!(windows) {
        format!(
            "{}\\System32\\cmd.exe",
            std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_owned())
        )
    } else {
        "/bin/true".to_owned()
    };
    let (said, fine) = run(
        &mut app,
        &format!("add-record software Fake --dock=no --path=\"{program}\""),
    );
    assert!(fine, "{said}");
    let (said, fine) = run(&mut app, "software-open fake");
    assert!(fine && said.contains("started Fake"), "{said}");
    let page = app.page("software", None).unwrap();
    assert!(page.actions.iter().any(|one| one.label == "Open Fake"));
    let (said, fine) = run(&mut app, "software-open Fake /no/such/drawing.dwg");
    assert!(!fine && said.contains("does not exist"), "{said}");

    // Taking the programs found in again adds nothing twice.
    let (_, fine) = run(&mut app, "software-use-found");
    assert!(fine);
    let count = app.program_records().unwrap().len();
    let (_, fine) = run(&mut app, "software-use-found");
    assert!(fine);
    assert_eq!(app.program_records().unwrap().len(), count);

    // An AI may start a program of the person but not add, change or import one.
    assert!(session::ai_refusal(&app, "software-open Fake").is_none());
    for line in [
        "add-record software Evil --path=/bin/sh",
        "software-use-found",
        "import-container x.html",
        "set-record q-0001 --path=/bin/sh",
    ] {
        let id = app.program_records().unwrap()[0].id.clone();
        let line = line.replace("q-0001", &id);
        assert!(
            session::ai_refusal(&app, &line)
                .is_some_and(|why| why.contains("chosen by the person")),
            "{line}"
        );
    }
    assert!(session::ai_refusal(&app, "add-record cost-entry A --amount=1").is_none());
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn the_project_folder_is_chosen_once_and_everything_is_saved_in_it_with_a_subfolder_for_each_kind_of_program(
) {
    let directory = std::env::temp_dir().join(format!("open-eqms-folder-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let journal = journal::Journal::at(directory.join("state.journal"));
    let mut app = DemoApp::new();
    let run = |app: &mut DemoApp, line: &str| session::run_line(app, &journal, line);

    // No folder is chosen: the usual one, and the page says so.
    assert_eq!(app.documents_folder(), "project-documents");
    assert!(app.program_folder("CAD").is_none());
    let page = app.page("projectfolder", None).unwrap();
    assert_eq!(page.kpis[0].value, "not chosen");

    // Chosen at the start: the newest record is the one in use.
    let first = directory.join("first");
    let second = directory.join("second");
    for folder in [&first, &second] {
        let line = format!(
            "add-record project-folder Project --path=\"{}\"",
            folder.display()
        );
        let (said, fine) = run(&mut app, &line);
        assert!(fine, "{said}");
    }
    assert_eq!(app.documents_folder(), second.display().to_string());
    assert_eq!(app.program_folder("CAD"), Some(second.join("CAD")));
    let page = app.page("projectfolder", None).unwrap();
    assert_eq!(page.kpis[0].value, second.display().to_string());

    // The documents go there without naming the folder.
    let (said, fine) = run(&mut app, "make-documents --for=owner");
    assert!(fine, "{said}");
    assert!(second.join("Document_Index.csv").is_file(), "{said}");
    assert!(!first.exists());

    // The CAD program starts in its folder and a name alone is found there.
    let program = if cfg!(windows) {
        format!(
            "{}\\System32\\cmd.exe",
            std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_owned())
        )
    } else {
        "/bin/true".to_owned()
    };
    let (_, fine) = run(
        &mut app,
        &format!("add-record software Fake --dock=no --path=\"{program}\""),
    );
    assert!(fine);
    let (said, fine) = run(&mut app, "software-open Fake");
    assert!(fine && said.contains("CAD"), "{said}");
    assert!(second.join("CAD").is_dir());
    std::fs::write(second.join("CAD").join("housing.step"), b"x").unwrap();
    let page = app.page("software", None).unwrap();
    assert!(page
        .actions
        .iter()
        .any(|one| one.label == "Open housing.step with Fake"));
    assert!(page
        .tables
        .iter()
        .any(|table| table.title.contains("Files in")
            && table
                .rows
                .iter()
                .any(|row| row.cells[0].plain() == "housing.step")));
    let (said, fine) = run(&mut app, "software-open Fake housing.step");
    assert!(fine && said.contains("housing.step"), "{said}");

    // A program of another kind keeps its files in the subfolder of its kind.
    let (said, fine) = run(
        &mut app,
        &format!("add-record software Sheet --kind=Spreadsheet --dock=no --path=\"{program}\""),
    );
    assert!(fine, "{said}");
    assert_eq!(
        app.program_folder("Spreadsheet"),
        Some(second.join("Spreadsheets"))
    );
    std::fs::create_dir_all(second.join("Spreadsheets")).unwrap();
    std::fs::write(second.join("Spreadsheets").join("costs.ods"), b"x").unwrap();
    let page = app.page("software", None).unwrap();
    assert!(page
        .actions
        .iter()
        .any(|one| one.label == "Open costs.ods with Sheet"));
    assert!(!page
        .actions
        .iter()
        .any(|one| one.label == "Open costs.ods with Fake"));
    let (said, fine) = run(&mut app, "software-open Sheet costs.ods");
    assert!(fine && said.contains("Spreadsheets"), "{said}");
    // Docking is on unless the record says no.
    let all = app.program_records().unwrap();
    assert!(all.iter().all(|one| !one.dock), "{all:?}");
    let (_, fine) = run(&mut app, "add-record software Docked --path=/bin/true");
    assert!(fine);
    assert!(app.program_records().unwrap().last().unwrap().dock);
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn a_lesson_is_put_together_from_the_claim_and_the_record_and_repeated_defects_are_shown() {
    let directory = std::env::temp_dir().join(format!("open-eqms-lesson-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let journal = journal::Journal::at(directory.join("state.journal"));
    let mut app = DemoApp::new();
    let run = |app: &mut DemoApp, line: &str| session::run_line(app, &journal, line);

    for title in ["\"Torn edge\"", "\"Crack at the corner\""] {
        let (said, fine) = run(
            &mut app,
            &format!("add-claim {title} --customer=C1 --received=2026-12-01 --line=L2"),
        );
        assert!(fine, "{said}");
    }
    let claim = app.page("claims", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    let (said, fine) = run(
        &mut app,
        &format!("add-record lesson Edges --claim={claim} --escape=\"no check at the line\""),
    );
    assert!(fine, "{said}");

    let page = app.page("lessons", Some(&claim)).unwrap();
    assert_eq!(page.title, "Lessons learned");
    assert_eq!(page.kpis[2].value, "1");
    assert!(page
        .tables
        .iter()
        .any(|table| table.title.starts_with("Seen before") && table.rows.len() == 1));
    let detail = page.detail.expect("the lesson of the claim");
    assert!(detail
        .fields
        .iter()
        .any(|(name, value)| name.starts_with("Escape point")
            && value.plain() == "no check at the line"));
    assert!(detail
        .fields
        .iter()
        .any(|(name, value)| name == "Written by" && value.plain() == "a person"));
    assert!(page
        .findings
        .iter()
        .any(|finding| finding.title.starts_with("Lessons that do not say")));

    // An AI suggests only as a suggestion, and does not change or approve a lesson.
    assert!(session::ai_refusal(&app, "add-record lesson X --claim=c").is_some());
    assert!(
        session::ai_refusal(&app, "add-record lesson X --claim=c --source=ai-suggestion").is_none()
    );
    let record = app.lesson_ids().unwrap()[0].clone();
    for line in [
        format!("set-record {record} --escape=x"),
        format!("set-record-status {record} verified"),
    ] {
        assert!(session::ai_refusal(&app, &line).is_some(), "{line}");
    }
    // Obsolete lessons no longer count.
    let (said, fine) = run(&mut app, &format!("set-record-status {record} obsolete"));
    assert!(fine, "{said}");
    assert_eq!(app.page("lessons", None).unwrap().kpis[2].value, "0");
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn know_how_says_who_can_apply_it_whether_it_is_proven_and_whether_the_problem_came_back() {
    let directory = std::env::temp_dir().join(format!("open-eqms-knowhow-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let journal = journal::Journal::at(directory.join("state.journal"));
    let mut app = DemoApp::new();
    let run = |app: &mut DemoApp, line: &str| {
        let (said, fine) = session::run_line(app, &journal, line);
        assert!(fine, "{line}: {said}");
    };
    run(
        &mut app,
        "add-claim \"Torn edge\" --customer=C1 --received=2026-01-10",
    );
    let claim = app.page("claims", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    // Two people, one of whom can apply the skill alone.
    run(&mut app, "add-record skill Ana --skill=Extrusion --level=3");
    run(&mut app, "add-record skill Bo --skill=extrusion --level=2");
    run(
        &mut app,
        &format!(
            "add-record know-how \"Die wear tears the edge\" --cause=wear --action=check --evidence=photos \
             --applicability=L2 --authority=Ana --skill=Extrusion --source_record={claim} --confirmed=2026-02-01"
        ),
    );
    let page = app.page("knowhow", None).unwrap();
    assert_eq!(page.title, "Know-how");
    let kpi = |page: &crate::view_model::Page, label: &str| {
        page.kpis
            .iter()
            .find(|kpi| kpi.label == label)
            .map(|kpi| kpi.value.clone())
            .unwrap()
    };
    assert_eq!(kpi(&page, "On one person"), "1");
    assert_eq!(kpi(&page, "Thinly written"), "0");
    assert_eq!(kpi(&page, "Proven"), "0");
    assert_eq!(kpi(&page, "Came back"), "0");
    assert!(page
        .tables
        .iter()
        .any(|table| table.title.starts_with("What would leave")));

    // Verified with evidence it is proven; a later claim of the same defect counts as back.
    let id = app.know_how_ids().unwrap()[0].clone();
    run(&mut app, &format!("set-record-status {id} verified_action"));
    run(
        &mut app,
        "add-claim \"Crack again\" --customer=C1 --received=2026-03-10",
    );
    run(
        &mut app,
        &format!("add-record know-how-reuse \"Line 3\" --knowhow={id} --date=2026-04-01 --outcome=worked"),
    );
    run(&mut app, "add-record skill Cy --skill=Extrusion --level=4");
    let page = app.page("knowhow", Some(&id)).unwrap();
    assert_eq!(kpi(&page, "Proven"), "1");
    assert_eq!(kpi(&page, "Two or more"), "1");
    assert_eq!(kpi(&page, "Used again"), "1 of 1");
    assert_eq!(kpi(&page, "Came back"), "1");
    assert!(page
        .findings
        .iter()
        .any(|finding| finding.title.starts_with("The problem came back")));

    assert!(session::ai_refusal(&app, "add-record know-how X").is_some());
    assert!(session::ai_refusal(&app, "add-record know-how X --source=ai-suggestion").is_none());
    assert!(session::ai_refusal(&app, "add-record know-how-reuse X").is_some());
    assert!(session::ai_refusal(&app, &format!("set-record-status {id} reusable")).is_some());
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn what_happened_before_a_claim_is_gathered_by_work_order_line_product_and_machine() {
    let directory = std::env::temp_dir().join(format!("open-eqms-timeline-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let journal = journal::Journal::at(directory.join("state.journal"));
    let mut app = DemoApp::new();
    let run = |app: &mut DemoApp, line: &str| {
        let (said, fine) = session::run_line(app, &journal, line);
        assert!(fine, "{line}: {said}");
    };
    let empty = app.page("claimtimeline", None).unwrap();
    assert!(empty.findings[0].title.starts_with("No claim yet"));

    run(
        &mut app,
        "add-claim \"Old tear\" --customer=C1 --received=2025-05-01 --pattern=length --product=P1",
    );
    run(
        &mut app,
        "add-record nonconformity \"Porous part\" --part=P1 --date=2026-02-20",
    );
    run(
        &mut app,
        "add-record nonconformity \"Long ago\" --part=P1 --date=2025-01-01",
    );
    run(
        &mut app,
        "add-record nonconformity \"Other part\" --part=P2 --date=2026-02-20",
    );
    run(
        &mut app,
        "add-claim \"Torn edge\" --customer=C1 --received=2026-03-10 --pattern=length --product=P1 --work-order=WO-7",
    );
    let claim = app.page("claims", None).unwrap().tables[0]
        .rows
        .iter()
        .map(|row| row.id.clone())
        .max_by(|a, b| crate::ids::in_order(a, b))
        .unwrap();

    let page = app.page("claimtimeline", Some(&claim)).unwrap();
    assert_eq!(page.title, "Before the claim");
    let events = |page: &crate::view_model::Page| -> Vec<String> {
        page.tables
            .iter()
            .find(|table| table.title.starts_with("Events"))
            .unwrap()
            .rows
            .iter()
            .map(|row| format!("{:?}", row.cells))
            .collect()
    };
    let all = events(&page);
    // The old claim of the same pattern stays however old; the old nonconformity and the one
    // of another part are not there.
    assert!(all.iter().any(|one| one.contains("Old tear")));
    assert!(all
        .iter()
        .any(|one| one.contains("Porous part") && one.contains("-18")));
    assert!(!all
        .iter()
        .any(|one| one.contains("Long ago") || one.contains("Other part")));
    assert_eq!(page.charts.len(), 1);

    // One lane alone, and one event of it with why it is there.
    let failures = app
        .page("claimtimeline", Some(&format!("{claim}~failures")))
        .unwrap();
    assert!(events(&failures).iter().all(|one| one.contains("Failures")));
    let row = failures
        .tables
        .iter()
        .find(|table| table.title == "Events: Failures")
        .unwrap()
        .rows[0]
        .id
        .clone();
    let picked = app.page("claimtimeline", Some(&row)).unwrap();
    assert!(picked.detail.unwrap().title.contains("Porous part"));
    assert!(app
        .page("claimtimeline", Some(&format!("{claim}~weather")))
        .is_err());
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn the_time_line_of_a_claim_reaches_its_order_machine_material_and_measured_values() {
    let mut app = quality_app();
    let id = |said: String, prefix: &str| -> String {
        let at = said
            .find(prefix)
            .unwrap_or_else(|| panic!("no {prefix} in {said}"));
        said[at..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect()
    };
    let machine = id(
        run_ok(
            &mut app,
            "register-asset --identity-label=\"Lathe L-1\" --asset-class=machine --serial-number=L1",
        ),
        "asset-",
    );
    let order = id(
        run_ok(
            &mut app,
            &format!("add-production-order \"Housing run\" --product=Housing --quantity=500 --due=2026-03-20 --machine={machine} --work-order=WO-7 --line=L1 --start=2026-03-01"),
        ),
        "q-",
    );
    for line in [
        format!("report-shift {order} --date=2026-03-02 --shift=A --outcome=partial"),
        format!("report-scrap {order} 6 --reason=tool"),
        format!("report-downtime {machine} 40 --reason=breakdown --date=2026-03-03"),
        format!("add-maintenance \"Spindle\" --machine={machine} --kind=corrective --planned=2026-03-04"),
    ] {
        run_ok(&mut app, &line);
    }
    let lot = id(
        run_ok(
            &mut app,
            "receive-lot Granulate --lot=L-9 --date=2026-02-25 --quantity=100 --supplier=S1",
        ),
        "q-",
    );
    run_ok(
        &mut app,
        &format!("issue-lot {lot} 10 --date=2026-03-01 --order={order}"),
    );
    run_ok(
        &mut app,
        "record-value q-0012 24 --basis=measured --reference=gauge --sample=WO-7 --date=2026-03-02",
    );
    let claim = id(
        run_ok(
            &mut app,
            "add-claim \"Torn edge\" --customer=C1 --received=2026-03-10 --work-order=WO-7",
        ),
        "q-",
    );
    let page = app.page("claimtimeline", Some(&claim)).unwrap();
    let events = page
        .tables
        .iter()
        .find(|table| table.title == "Events")
        .unwrap()
        .rows
        .iter()
        .map(|row| format!("{:?}", row.cells))
        .collect::<Vec<_>>()
        .join("\n");
    for expected in [
        "Order Housing run planned to start",
        "Shift A: partial",
        "Scrap 6 pieces: tool",
        "Stop of 40 minutes: breakdown",
        "corrective maintenance: Spindle",
        "Granulate lot L-9 issued",
        "Granulate lot L-9 received S1",
        "measured: 24",
    ] {
        assert!(events.contains(expected), "{expected}\n{events}");
    }
}

#[test]
fn a_problem_is_worked_through_its_method_and_only_accepted_records_are_evidence() {
    let mut app = quality_app();
    let empty = app.page("problemsolving", None).unwrap();
    assert!(empty.findings[0].title.starts_with("No problem yet"));
    run_ok(
        &mut app,
        "add-failure-mode q-0012 \"Valve stuck\" --effect=\"No cooling\" --effect-level=end --severity=7",
    );
    run_ok(
        &mut app,
        "add-record engineering-change \"New valve seat\" --due=2026-03-01 --part=P1",
    );
    run_ok(
        &mut app,
        "add-record problem \"Valve stuck on cooling\" --method=five_why --symptom=\"valve stays shut\" --product=P1 --date=2026-03-10",
    );
    let id = app.problem_ids().unwrap()[0].clone();
    let table = |page: &crate::view_model::Page, start: &str| {
        page.tables
            .iter()
            .find(|table| table.title.starts_with(start))
            .unwrap()
            .rows
            .clone()
    };
    let kpi = |page: &crate::view_model::Page, label: &str| {
        page.kpis
            .iter()
            .find(|kpi| kpi.label == label)
            .unwrap()
            .value
            .clone()
    };
    let page = app.page("problemsolving", None).unwrap();
    assert_eq!(table(&page, "Steps of 5 Why").len(), 8);
    assert_eq!(kpi(&page, "Steps"), "0 of 8");
    // The change before it and the failure mode of the same words are suggested.
    let related = table(&page, "Possibly related");
    let texts = format!("{related:?}");
    assert!(
        texts.contains("New valve seat") && texts.contains("Before the problem"),
        "{texts}"
    );
    assert!(
        texts.contains("FMEA failure mode") && texts.contains("same words: stuck, valve"),
        "{texts}"
    );

    run_ok(
        &mut app,
        &format!(
            "add-record problem-entry \"Why 1\" --problem={id} --content=seized --date=2026-03-11"
        ),
    );
    run_ok(
        &mut app,
        &format!("add-record problem-entry \"Why 2\" --problem={id} --content=corrosion --source=ai-suggestion"),
    );
    run_ok(
        &mut app,
        &format!(
            "add-record problem-hypothesis \"Corrosion of the seat\" --problem={id} --test=section"
        ),
    );
    let cause = app.problem_ids().unwrap().last().unwrap().clone();
    let page = app.page("problemsolving", Some(&id)).unwrap();
    // What an AI wrote is shown as such and does not fill the step.
    assert_eq!(kpi(&page, "Steps"), "1 of 8");
    assert!(format!("{:?}", table(&page, "Steps of")).contains("[AI suggestion] corrosion"));
    assert_eq!(kpi(&page, "Evidence"), "0");

    // Picking a suggestion offers to accept it; nothing is evidence before that.
    let row = table(&page, "Possibly related")[0].id.clone();
    let record = row.split_once('@').unwrap().1.to_owned();
    let picked = app.page("problemsolving", Some(&row)).unwrap();
    let accept = picked
        .actions
        .iter()
        .find(|action| action.label == "Accept as evidence")
        .unwrap()
        .command
        .clone();
    assert_eq!(accept, format!("accept-evidence {id} {record}"));
    run_rejected(&mut app, &format!("accept-evidence {id} q-9999"));
    run_rejected(&mut app, &format!("{accept} --bearing=maybe"));
    run_ok(
        &mut app,
        &format!("{accept} --bearing=supports --hypothesis={cause}"),
    );
    run_rejected(&mut app, &accept);
    run_ok(&mut app, &format!("set-record-status {cause} confirmed"));
    run_ok(&mut app, &format!("set-record-status {id} closed"));
    let page = app.page("problemsolving", Some(&id)).unwrap();
    assert_eq!(kpi(&page, "Evidence"), "1");
    assert_eq!(kpi(&page, "Confirmed"), "1");
    assert!(table(&page, "Possibly related")
        .iter()
        .all(|one| one.id != row));
    let titles: Vec<_> = page
        .findings
        .iter()
        .map(|finding| finding.title.as_str())
        .collect();
    assert!(
        titles.contains(&"Closed with reviews still open"),
        "{titles:?}"
    );
    assert!(
        !titles.contains(&"Confirmed without evidence that supports it"),
        "{titles:?}"
    );

    assert!(session::ai_refusal(&app, &accept).is_some());
    assert!(session::ai_refusal(&app, &format!("set-record-status {id} open")).is_some());
    assert!(session::ai_refusal(&app, "add-record problem-hypothesis X").is_some());
    assert!(session::ai_refusal(
        &app,
        "add-record problem-hypothesis X --source=ai-suggestion"
    )
    .is_none());
}

#[test]
fn a_problem_closes_the_loop_through_the_fmea_and_says_when_it_comes_back() {
    let mut app = quality_app();
    let created = |said: String| -> String {
        let at = said
            .find("q-")
            .unwrap_or_else(|| panic!("no record in {said}"));
        said[at..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect()
    };
    let mode = created(run_ok(
        &mut app,
        "add-failure-mode q-0012 \"Valve stuck\" --effect=\"No cooling\" --effect-level=end --severity=7",
    ));
    let cause = created(run_ok(
        &mut app,
        &format!(
            "add-failure-cause {mode} \"Corrosion\" --type=process --occurrence=4 --detection=5"
        ),
    ));
    let action = created(run_ok(
        &mut app,
        &format!("add-action {cause} \"Stainless seat\" --type=design --responsible=Ana --due=2026-03-20"),
    ));
    let id = created(run_ok(
        &mut app,
        "add-record problem \"Valve stuck shut\" --method=pdca --date=2026-03-10",
    ));
    let loop_of = |app: &mut DemoApp, select: &str| -> Vec<String> {
        app.page("problemsolving", Some(select))
            .unwrap()
            .tables
            .iter()
            .find(|table| table.title == "Closed loop")
            .unwrap()
            .rows
            .iter()
            .map(|row| format!("{:?}", row.cells))
            .collect()
    };
    let stages = loop_of(&mut app, &id);
    assert_eq!(stages.len(), 10);
    assert!(stages[2].contains("missing") && stages[2].contains("none linked"));

    // The FMEA line of the same words is offered, and picking it offers the link.
    let page = app.page("problemsolving", Some(&id)).unwrap();
    let known = page
        .tables
        .iter()
        .find(|table| table.title == "What the FMEA already knows")
        .unwrap();
    assert_eq!(known.rows[0].id, format!("{id}@{cause}"));
    let picked = app.page("problemsolving", Some(&known.rows[0].id)).unwrap();
    let link = format!("link-fmea {id} {cause}");
    assert!(picked.actions.iter().any(|one| one.command == link));
    assert!(session::ai_refusal(&app, &link).is_some());
    run_rejected(&mut app, &format!("link-fmea {id} q-0012"));
    run_ok(&mut app, &link);
    run_ok(&mut app, &format!("set-action-status {action} completed"));
    run_ok(
        &mut app,
        &format!("set-record {id} --effective=yes --checked_on=2026-04-01"),
    );
    let stages = loop_of(&mut app, &id);
    assert!(
        stages[2].contains("done") && stages[2].contains("Valve stuck"),
        "{stages:?}"
    );
    assert!(
        stages[4].contains("Stainless seat (completed)"),
        "{stages:?}"
    );
    assert!(stages[5].contains("done"), "{stages:?}");
    assert!(stages[9].contains("watching"), "{stages:?}");

    // A nonconformity with the same words before the check does not count; one after it does.
    run_ok(
        &mut app,
        "add-record nonconformity \"Valve stuck again\" --date=2026-03-15",
    );
    assert!(loop_of(&mut app, &id)[9].contains("watching"));
    run_ok(
        &mut app,
        "add-record nonconformity \"Valve stuck on line\" --date=2026-05-02",
    );
    let page = app.page("problemsolving", Some(&id)).unwrap();
    assert!(page
        .findings
        .iter()
        .any(|finding| finding.title.starts_with("The problem came back")
            && finding.items.len() == 1));
}

#[test]
fn resilience_names_what_stands_alone_and_counts_no_person() {
    let mut app = DemoApp::new();
    let empty = app.page("resilience", None).unwrap();
    assert!(empty.tables.is_empty());
    let created = |said: String, prefix: &str| -> String {
        let at = said
            .find(prefix)
            .unwrap_or_else(|| panic!("no {prefix} in {said}"));
        said[at..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect()
    };
    let supplier = |app: &mut DemoApp, name: &str| {
        created(run_ok(app, &format!("add-record supplier {name}")), "q-")
    };
    let (one, two) = (supplier(&mut app, "S1"), supplier(&mut app, "S2"));
    let machine = created(
        run_ok(
            &mut app,
            "register-asset --identity-label=\"Press P-1\" --asset-class=machine --serial-number=P1",
        ),
        "asset-",
    );
    for line in [
        "add-record skill Ana --skill=Extrusion --level=3".to_owned(),
        "add-record skill Bo --skill=Extrusion --level=2".to_owned(),
        "add-record skill Ana --skill=Drying --level=4".to_owned(),
        "add-record skill Cy --skill=Drying --level=3".to_owned(),
        "add-record know-how \"Die wear\" --skill=extrusion".to_owned(),
        format!("add-record purchase-order PO1 --supplier={one} --material=Granulate"),
        format!("add-record purchase-order PO2 --supplier={two} --material=Granulate"),
        format!("add-record purchase-order PO3 --supplier={one} --material=Dye"),
        format!("add-production-order \"Run\" --product=Housing --quantity=5 --due=2026-05-01 --machine={machine}"),
        "add-record role Planner --responsibilities=planning".to_owned(),
        "add-record nonconformity \"Burr\"".to_owned(),
        "add-record nonconformity \"burr\"".to_owned(),
    ] {
        run_ok(&mut app, &line);
    }
    let page = app.page("resilience", None).unwrap();
    let kpi = |label: &str| {
        page.kpis
            .iter()
            .find(|kpi| kpi.label == label)
            .unwrap()
            .value
            .clone()
    };
    assert_eq!(kpi("Skills"), "1 of 2");
    assert_eq!(kpi("Know-how"), "0 of 1");
    assert_eq!(kpi("Materials"), "1 of 2");
    assert_eq!(kpi("Products"), "0 of 1");
    // Role without a deputy, the nonconformity twice.
    assert_eq!(kpi("Observed"), "2");
    let skills = format!("{:?}", page.tables[0].rows[0].cells);
    assert!(
        skills.contains("Extrusion")
            && skills.contains("only one")
            && skills.contains("learning: Bo"),
        "{skills}"
    );
}

#[test]
fn export_database_writes_everything_once_and_leaves_a_file_that_is_there_alone() {
    let path = std::env::temp_dir().join(format!("open-eqms-export-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let file = path.to_str().unwrap().to_owned();
    let mut app = quality_app();
    let said = run_ok(
        &mut app,
        &format!("export-database \"{}\"", file.replace('\\', "/")),
    );
    assert!(said.contains("read back and equal"), "{said}");
    let store = open_eqms_storage_sqlite::SqliteStore::open(&path, "").unwrap();
    assert!(store.highest_append_index().unwrap() > 0);
    drop(store);
    let before = std::fs::read(&path).unwrap();
    assert!(app
        .export_database(&file)
        .unwrap_err()
        .contains("is there already"));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn break_even_counts_pieces_and_names_what_is_not_entered() {
    let mut app = DemoApp::new();
    for line in [
        "add-record cost-model Housing --material=2 --labour=1 --machine=1 --overhead=1 --price=9 --fixed=1000 --volume=500",
        "add-record cost-model Cover --material=4 --price=3 --fixed=100",
        "add-record cost-model Shaft --material=1 --price=4 --fixed=100 --volume=10 --basis=\"quote of May\"",
        "add-record cost-model Pin --material=1",
    ] {
        run_ok(&mut app, line);
    }
    let page = app.page("costmodels", None).unwrap();
    let table = page
        .tables
        .iter()
        .find(|table| table.title == "Break-even")
        .expect("the break-even table");
    let row = |at: usize| format!("{:?}", table.rows[at].cells);
    // 1000 / (9 - 5) = 250 pieces; 500 planned give 1000 over.
    for expected in ["\"250\"", "\"1000.00\"", "pays off"] {
        assert!(row(0).contains(expected), "{expected}: {}", row(0));
    }
    assert!(row(1).contains("never"), "{}", row(1));
    // 100 / 3 rounds up to 34.
    for expected in [
        "\"34\"",
        "short of it",
        "without work, machine, overheads",
        "quote of May",
    ] {
        assert!(row(2).contains(expected), "{expected}: {}", row(2));
    }
    assert!(row(3).contains("no price"), "{}", row(3));
}

#[test]
fn a_gate_keeps_the_figures_of_its_day_and_a_product_says_its_state() {
    let mut app = DemoApp::new();
    for line in [
        "add-record cost-model Housing --material=2 --labour=1 --price=8 --fixed=1000 --volume=500",
        "add-record cost-model Cover --material=4 --price=3 --fixed=100",
    ] {
        run_ok(&mut app, line);
    }
    let models = app.page("costmodels", None).unwrap();
    let (housing, cover) = (
        models.tables[0].rows[0].id.clone(),
        models.tables[0].rows[1].id.clone(),
    );
    for line in [
        format!("add-record gate-review Housing --gate=design --result=go --costmodel={housing}"),
        format!("add-record gate-review Cover --gate=concept --result=go_with_conditions --costmodel={cover}"),
        "add-record gate-review Shaft --gate=prototype --result=go".to_owned(),
    ] {
        run_ok(&mut app, &line);
    }
    let gates = |app: &mut DemoApp| {
        let page = app.page("stagegates", None).unwrap();
        // The kept figures are not repeated in the list of records.
        assert!(!page.tables[0]
            .columns
            .iter()
            .any(|column| column == "Break-even at the gate"));
        let table = page
            .tables
            .iter()
            .find(|table| table.title == "Break-even at the gate and now")
            .expect("the table of gates")
            .clone();
        (table, format!("{:?}", page.findings))
    };
    let (table, findings) = gates(&mut app);
    let row = |table: &crate::view_model::Table, at: usize| format!("{:?}", table.rows[at].cells);
    // 1000 / (8 - 3) = 200 pieces.
    assert!(
        row(&table, 0).contains("break-even pieces 200"),
        "{}",
        row(&table, 0)
    );
    assert!(row(&table, 0).contains("unchanged"));
    assert!(row(&table, 2).contains("no estimate"));
    assert!(
        findings.contains("Passed without a break-even estimate"),
        "{findings}"
    );
    assert!(findings.contains("did not pay off"), "{findings}");
    assert!(!findings.contains("has moved"), "{findings}");

    // A dearer material moves what is counted today, not what the gate was passed on.
    run_ok(&mut app, &format!("set-record {housing} --material=4"));
    let (table, findings) = gates(&mut app);
    let moved = row(&table, 0);
    assert!(moved.contains("break-even pieces 200"), "{moved}");
    assert!(moved.contains("break-even pieces 334"), "{moved}");
    assert!(moved.contains("\"moved\""), "{moved}");
    assert!(findings.contains("has moved"), "{findings}");

    // The figures are the program's: nobody types them or swaps the model afterwards.
    let gate = table.rows[0].id.clone();
    for line in [
        "add-record gate-review Pin --result=go --at_gate=fine".to_owned(),
        format!("set-record {gate} --at_gate=fine"),
        format!("set-record {gate} --costmodel={cover}"),
        "add-record gate-review Pin --gate=design".to_owned(),
    ] {
        run_rejected(&mut app, &line);
    }
    let form = app
        .easy_form(Some(&gate), "New gate review", false)
        .unwrap();
    assert!(!format!("{form:?}").contains("at_gate"));

    // The state of a product is said on its record, and what is left open is read beside it.
    for line in [
        "add-record product-life Housing --cost_development=1000 --cost_support=250,5 --basis=\"first estimate\"",
        "add-record service-case \"Leaking seal\" --product=housing --cost=40",
        "add-record service-case \"Loose clip\" --product=Bracket",
    ] {
        run_ok(&mut app, line);
    }
    let life = app.page("productlife", None).unwrap();
    let product = life.tables[0].rows[0].id.clone();
    let shown = format!("{:?}", life.tables);
    for expected in [
        "\"40.00\"",
        "\"1250.50\"",
        "production, ending it",
        "introduction",
    ] {
        assert!(shown.contains(expected), "{expected}: {shown}");
    }
    let findings = format!("{:?}", life.findings);
    assert!(
        findings.contains("no lifecycle state") && findings.contains("Bracket"),
        "{findings}"
    );
    assert!(!findings.contains("Withdrawn with service"), "{findings}");

    run_ok(&mut app, &format!("set-record-status {product} withdrawn"));
    let findings = format!("{:?}", app.page("productlife", None).unwrap().findings);
    assert!(
        findings.contains("Withdrawn with service still open"),
        "{findings}"
    );
    run_ok(
        &mut app,
        &format!("set-record-status {product} service_only"),
    );
    let findings = format!("{:?}", app.page("productlife", None).unwrap().findings);
    assert!(findings.contains("until when is it served?"), "{findings}");
    run_rejected(
        &mut app,
        &format!("set-record {product} --served_until=soon"),
    );
}

#[test]
fn a_made_document_holds_what_the_table_of_the_page_leaves_out() {
    let folder = std::env::temp_dir().join(format!("open-eqms-rest-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let name = folder.to_string_lossy().replace('\\', "/");
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        "add-record concept-review Snapfit --date=2026-04-02 --result=accepted --findings=\"Rib too thin\" --follow_up=\"Thicken the rib\"",
    );
    run_ok(
        &mut app,
        &format!("make-documents concepts --folder={name}"),
    );
    let made = folder
        .join("02_APQP_Product_Design")
        .join("Concept_Selection.md");
    let text = std::fs::read_to_string(made).unwrap();
    for expected in [
        "the rest of each record",
        "| Findings | Rib too thin |",
        "| Next step | Thicken the rib |",
    ] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }
    assert_eq!(text.matches("\n## Concept reviews\n").count(), 1, "{text}");
    // The one HTML file holds them too.
    let (html, _) = app.export_html().unwrap();
    assert!(
        html.contains("the rest of each record") && html.contains("<td>Thicken the rib</td>"),
        "the export leaves the longer fields out"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn an_uncertainty_budget_and_a_sampling_plan_are_counted_from_their_records() {
    let mut app = DemoApp::new();
    for line in [
        "add-record uncertainty-component Gauge --budget=\"Diameter, micrometer\" --given=certificate --value=0.004 --k=2 --unit=mm",
        "add-record uncertainty-component Reading --budget=\"Diameter, micrometer\" --given=repeatability --value=0.003 --readings=1 --tolerance=0.05",
        "add-record uncertainty-component Step --budget=\"Height, caliper\" --given=resolution --value=0.02 --tolerance=0.03",
    ] {
        run_ok(&mut app, line);
    }
    let page = app.page("uncertainty", None).unwrap();
    let results = page
        .tables
        .iter()
        .find(|table| table.title == "Uncertainty of each measurement")
        .unwrap();
    let shown = format!("{:?}", results.rows);
    // sqrt(0.002^2 + 0.003^2) = 0.003606; U = 0.007211; left = 0.05 - 2 U = 0.0356.
    for expected in ["Diameter, micrometer", "0.0036", "0.0072", "0.0356"] {
        assert!(shown.contains(expected), "{expected}: {shown}");
    }
    let findings = format!("{:?}", page.findings);
    assert!(
        findings.contains("No repeatability") && findings.contains("Height, caliper"),
        "{findings}"
    );
    assert_eq!(page.charts.len(), 1);

    for line in [
        "add-record sampling-plan \"Seal rings\" --sample=50 --accept=1 --aql=1 --ltpd=5",
        "add-record sampling-plan \"Clips\" --lot=10 --sample=3 --accept=0 --aql=20",
    ] {
        run_ok(&mut app, line);
    }
    let page = app.page("acceptancesampling", None).unwrap();
    let plans = page
        .tables
        .iter()
        .find(|table| table.title == "What each plan lets through")
        .unwrap();
    let shown = format!("{:?}", plans.rows);
    // 91.1 % at 1 % defective, 27.9 % at 5 %; 56/120 of the small lot.
    for expected in ["91.1 %", "27.9 %", "46.7 %"] {
        assert!(shown.contains(expected), "{expected}: {shown}");
    }
    let findings = format!("{:?}", page.findings);
    assert!(
        findings.contains("Poor lots get through") && findings.contains("Good lots are rejected")
    );
    assert_eq!(page.charts[0].points.len(), 21);

    let id = plans.rows[0].id.clone();
    for line in [
        "add-record sampling-plan Bad --sample=5 --accept=5".to_owned(),
        "add-record sampling-plan Bad --sample=2.5 --accept=0".to_owned(),
        "add-record sampling-plan Bad --lot=3 --sample=5 --accept=0".to_owned(),
        format!("set-record {id} --accept=80"),
    ] {
        run_rejected(&mut app, &line);
    }
}

#[test]
fn a_component_of_uncertainty_takes_its_spread_from_a_study_of_the_gauge() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        r#"add-msa-study "Thermocouple study" --appraisers=2 --parts=3 --trials=2 --date=2026-12-01 --tolerance=60 --values="10 12 20 21 30 30 11 12 20 22 31 29""#,
    );
    let study = app.page("msa", None).unwrap().first_row().unwrap();
    run_ok(
        &mut app,
        &format!("add-record uncertainty-component Repeatability --budget=Temperature --given=repeatability --study={study}"),
    );
    let page = app.page("uncertainty", None).unwrap();
    let shown = format!("{:?}", page.tables);
    // Average range 8/6, times K1 = 0.8862 for two trials: 1.18.
    assert!(shown.contains("\"1.18\""), "{shown}");
    assert!(
        shown.contains(&format!("Gage R&R {study} of 2026-12-01")),
        "{shown}"
    );
    assert!(!format!("{:?}", page.findings).contains("No repeatability"));

    let id = page.tables[0].rows[0].id.clone();
    // The form offers the studies; a correction starts from the one the component names.
    let offered = format!("(\"{study}\", \"{study} Gage R&R: Thermocouple study\")");
    let form = app
        .easy_form(None, "New uncertainty component", false)
        .unwrap();
    assert!(format!("{form:?}").contains(&offered), "{form:?}");
    let form = app.easy_form(Some(&id), "Correct record", false).unwrap();
    let kept = format!("default: \"{study}\"");
    assert!(format!("{form:?}").contains(&offered), "{form:?}");
    assert!(format!("{form:?}").contains(&kept), "{form:?}");
    for line in [
        format!("add-record uncertainty-component Two --budget=T --given=repeatability --value=1 --study={study}"),
        format!("add-record uncertainty-component Two --budget=T --given=certificate --study={study}"),
        "add-record uncertainty-component Two --budget=T --given=repeatability --study=q-9999".to_owned(),
        "add-record uncertainty-component Two --budget=T".to_owned(),
        format!("set-record {id} --value=2"),
        format!("set-record {id} --given=standard"),
    ] {
        run_rejected(&mut app, &line);
    }
    // Typed by hand again: the study is taken away with the value given.
    run_ok(&mut app, &format!("set-record {id} --study=- --value=2"));
}

#[test]
fn a_delivery_checked_by_a_sampling_plan_passes_or_fails_by_it() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        "add-record sampling-plan Seals --sample=50 --accept=1",
    );
    let plan = app
        .page("acceptancesampling", None)
        .unwrap()
        .first_row()
        .unwrap();
    let base = format!(
        "add-receiving-inspection Seal --supplier=\"Supplier A\" --date=2026-12-01 --plan={plan}"
    );
    let said = run_ok(&mut app, &format!("{base} --delivered=1000 --defective=1"));
    assert!(said.contains("50 of 1000 checked, accepted"), "{said}");
    let said = run_ok(
        &mut app,
        &format!("{base} --delivered=1000 --defective=2 --findings=\"Two cut seals\""),
    );
    assert!(said.contains("rejected"), "{said}");
    // A delivery smaller than the sample is checked whole.
    let said = run_ok(&mut app, &format!("{base} --delivered=20 --defective=0"));
    assert!(said.contains("20 of 20 checked"), "{said}");
    for line in [
        format!("{base} --delivered=1000 --defective=2"),
        format!("{base} --delivered=1000 --defective=2 --result=accepted --findings=x"),
        format!("{base} --delivered=1000 --checked=10 --defective=0"),
        format!("{base} --delivered=1000"),
        "add-receiving-inspection Seal --supplier=A --date=2026-12-01 --delivered=5 --checked=5 --defective=6 --result=accepted".to_owned(),
    ] {
        run_rejected(&mut app, &line);
    }
    let form = app.easy_form(None, "Receiving inspection", false).unwrap();
    assert!(format!("{form:?}").contains(&format!("{plan} Seals")));
}

#[test]
fn a_chart_by_batch_takes_each_batch_as_a_subgroup() {
    let mut app = quality_app();
    let record = |app: &mut DemoApp, value: &str, batch: &str| {
        let batch = if batch.is_empty() {
            String::new()
        } else {
            format!(" --sample={batch}")
        };
        run_ok(
            app,
            &format!("record-value q-0012 {value} --basis=measured --reference=gauge{batch}"),
        );
    };
    // Without batches the view says what it needs and shows the single values.
    record(&mut app, "24", "");
    record(&mut app, "25", "");
    let page = app.page("spc-batch", Some("q-0012")).unwrap();
    assert!(format!("{:?}", page.findings).contains("batch or part"));
    assert_eq!(page.charts[0].points.len(), 2);

    for (value, batch) in [
        ("23", "B1"),
        ("25", "B1"),
        ("24", "B1"),
        ("26", "B2"),
        ("24", "B2"),
        ("25", "B2"),
        ("24", "B3"),
        ("24", "B3"),
        ("27", "B3"),
        ("25", "B4"),
    ] {
        record(&mut app, value, batch);
    }
    let page = app.page("spc-batch", Some("q-0012")).unwrap();
    // Three batches of three; the means are 24, 25 and 25.
    assert_eq!(page.charts[0].points, [24.0, 25.0, 25.0]);
    assert_eq!(page.charts[0].labels, ["B1", "B2", "B3"]);
    assert_eq!(page.charts[1].points, [2.0, 2.0, 3.0]);
    let said = format!("{:?}", page.findings);
    assert!(said.contains("B4 has 1 values, not 3"), "{said}");
    assert!(said.contains("2 values have no batch or part"), "{said}");
    assert!(said.contains("some values are not on the chart"), "{said}");
}

#[test]
fn the_method_pages_work_their_figures_out_of_the_records() {
    let mut app = DemoApp::new();
    let shown = |app: &mut DemoApp, page: &str| {
        let page = app.page(page, None).unwrap();
        format!("{:?} {:?}", page.tables, page.findings)
    };
    for line in [
        // Kano: two say it must be there, one that it delights.
        r#"add-record kano-answer "Quick clamp" --functional=expect --dysfunctional=dislike"#,
        r#"add-record kano-answer "quick clamp" --functional=neutral --dysfunctional=dislike"#,
        r#"add-record kano-answer "Quick clamp" --functional=like --dysfunctional=neutral"#,
        // Pugh: B is better on the heavier criterion, A is the datum.
        "add-record pugh-score Cost --decision=Fixture --concept=A --weight=3",
        "add-record pugh-score Cost --decision=Fixture --concept=B --score=better --weight=3",
        "add-record pugh-score Weight --decision=Fixture --concept=B --score=worse",
        // Make or buy: the two meet at 5000 pieces.
        "add-record make-buy Bracket --make_each=2 --make_fixed=10000 --buy_each=4 --pieces=6000",
        // A line of two stations; the second is over the takt.
        "add-record line-task Cut --line=L1 --station=S1 --seconds=40 --takt=50",
        "add-record line-task Bend --line=L1 --station=S2 --seconds=35",
        "add-record line-task Deburr --line=L1 --station=S2 --seconds=25",
    ] {
        run_ok(&mut app, line);
    }
    let kano = shown(&mut app, "kano");
    assert!(kano.contains("must-be") && kano.contains("\"3\""), "{kano}");
    let pugh = shown(&mut app, "conceptselection");
    assert!(pugh.contains("Text(\"2\")"), "{pugh}");
    assert!(pugh.contains("A is scored on 1 of 2 criteria"), "{pugh}");
    let made = shown(&mut app, "makebuy");
    assert!(made.contains("make above 5000 pieces"), "{made}");
    assert!(
        made.contains("22000.00") && made.contains("24000.00"),
        "{made}"
    );
    let line = shown(&mut app, "linebalancing");
    // 100 s of work at two stations of which the slower takes 60 s.
    assert!(line.contains("83 %"), "{line}");
    assert!(
        line.contains("L1, S2: 60 s against a takt of 50 s"),
        "{line}"
    );

    // A market and what was said to apply there.
    run_ok(&mut app, r#"add-record market "Northern market""#);
    let before = shown(&mut app, "markets");
    assert!(before.contains("nothing has been reviewed"), "{before}");
    let market = app.page("markets", None).unwrap().first_row().unwrap();
    for (name, rest) in [
        ("Marking", "--status=gap"),
        ("Labelling", "--status=compliant"),
        ("Declaration", "--status=compliant --evidence=DoC-1"),
    ] {
        let said = run_ok(
            &mut app,
            &format!("add-record compliance-requirement {name} --market={market}"),
        );
        let id = said
            .split_whitespace()
            .find(|word| word.starts_with("q-"))
            .unwrap()
            .trim_end_matches([':', ','])
            .to_owned();
        for part in rest.split_whitespace() {
            match part.strip_prefix("--status=") {
                Some(status) => run_ok(&mut app, &format!("set-record-status {id} {status}")),
                None => run_ok(&mut app, &format!("set-record {id} {part}")),
            };
        }
    }
    let gaps = shown(&mut app, "markets");
    assert!(
        gaps.contains("a gap") && gaps.contains("no evidence named"),
        "{gaps}"
    );
    assert!(!gaps.contains("Text(\"Declaration\")"), "{gaps}");

    // Breakdowns on three days, ten days apart.
    run_ok(&mut app, r#"add-equipment "Press 1" --location=Hall"#);
    for (minutes, date) in [(30, "2026-11-01"), (60, "2026-11-11"), (90, "2026-11-21")] {
        run_ok(
            &mut app,
            &format!("report-downtime asset-0001 {minutes} --reason=breakdown --date={date}"),
        );
    }
    let machines = shown(&mut app, "maintenance");
    assert!(
        machines.contains("Reliability") && machines.contains("10.0"),
        "{machines}"
    );
    assert!(app.page("maintenance", Some("asset-0001")).is_ok());
}

#[test]
fn the_design_flow_and_maintenance_sheets_follow_from_their_records() {
    let mut app = DemoApp::new();
    let shown = |app: &mut DemoApp, page: &str| {
        let page = app.page(page, None).unwrap();
        format!("{:?} {:?}", page.tables, page.findings)
    };
    for line in [
        r#"add-record customer-need "Opens with one hand" --importance=5 --product=Box"#,
        r#"add-record value-function "Holds the lid" --product=Box --importance=3 --cost=60"#,
        r#"add-record value-function "Carries load" --product=Box --importance=7 --cost=40"#,
        r#"add-record dvp-item "Drop test" --product=Box --requirement="survives 1 m" --due=2026-10-01"#,
        r#"add-record standard-profile "L 40x40x4" --stock_length=1000 --mass=2.42 --price=10"#,
        r#"add-record kanban-loop Lid --demand=100 --lead=2 --container=50 --safety=10 --cards=3"#,
        r#"add-record criticality "Press 1" --safety=low --quality=high --delivery=low"#,
        r#"add-record criticality "Fan" --safety=low --quality=low --delivery=low"#,
        r#"add-record rcm-item "Guard switch stuck" --equipment="Press 1" --hidden=yes"#,
        r#"add-record rcm-item "Bearing worn" --equipment="Press 1" --consequence=operational --monitorable=yes"#,
    ] {
        run_ok(&mut app, line);
    }
    let voc = shown(&mut app, "voc");
    assert!(voc.contains("not yet turned into a requirement"), "{voc}");
    let value = shown(&mut app, "valueanalysis");
    // 30 % of the importance for 60 % of the cost.
    assert!(
        value.contains("0.50") && value.contains("Holds the lid takes 60 %"),
        "{value}"
    );
    let dvp = shown(&mut app, "dvpr");
    assert!(dvp.contains("no acceptance criterion"), "{dvp}");
    let due = app.page("duedates", None).unwrap();
    assert!(format!("{:?}", due.tables).contains("Drop test"));

    let profile = app
        .page("standardprofiles", None)
        .unwrap()
        .first_row()
        .unwrap();
    assert!(shown(&mut app, "standardprofiles").contains("no source and date"));
    run_ok(
        &mut app,
        &format!("add-record profile-use Leg --profile={profile} --length=450 --quantity=4"),
    );
    let cutting = shown(&mut app, "profilecutting");
    // Two legs of 450 to a metre: two stock lengths, a tenth offcut, 20 for 2 m at 10.
    for figure in [
        "Text(\"1.80\")",
        "Text(\"10 %\")",
        "Text(\"20.00\")",
        "Text(\"4.36\")",
    ] {
        assert!(cutting.contains(figure), "{figure}: {cutting}");
    }
    let kanban = shown(&mut app, "kanban");
    assert!(kanban.contains("3 cards, 5 needed"), "{kanban}");
    let classes = shown(&mut app, "criticality");
    assert!(
        classes.contains("Pill(\"A\"") && classes.contains("Pill(\"C\""),
        "{classes}"
    );
    // Press 1 is class A and has failures analysed, so nothing is listed as not analysed.
    assert!(!classes.contains("no failure analysed"), "{classes}");
    let rcm = shown(&mut app, "rcm");
    // Hidden, can hurt, nothing finds or prevents it.
    assert!(
        rcm.contains("redesign needed") && rcm.contains("condition-based task"),
        "{rcm}"
    );
    assert!(rcm.contains("no task written"), "{rcm}");
}

#[test]
fn knowledge_value_and_the_work_instruction_guides_follow_from_the_records() {
    let mut app = DemoApp::new();
    let shown = |app: &mut DemoApp, page: &str| {
        let page = app.page(page, None).unwrap();
        format!("{:?} {:?}", page.tables, page.findings)
    };
    run_ok(
        &mut app,
        r#"add-record know-how "Die wear tears the edge" --skill=Extrusion --replacement_hours=40 --ip=to_protect"#,
    );
    let knowhow = app.page("knowhow", None).unwrap().first_row().unwrap();
    for rest in [
        "--outcome=worked --saving=500 --saving_evidence=CR-7",
        "--outcome=not_checked --saving=900",
    ] {
        run_ok(
            &mut app,
            &format!("add-record know-how-reuse Line --knowhow={knowhow} {rest}"),
        );
    }
    let value = shown(&mut app, "knowhow");
    assert!(value.contains("Text(\"500\")"), "{value}");
    assert!(
        value.contains("900 for") && value.contains("not counted"),
        "{value}"
    );
    assert!(
        value.contains("40 hours to work out again, 0 can apply it"),
        "{value}"
    );
    assert!(value.contains("not an accounting valuation"), "{value}");

    // Two attempts at the first step, then the third step ahead of the second.
    for line in [
        "add-record guide-step Lamp --guide=engineering_automotive --step=1 --verdict=failed",
        "add-record guide-step Lamp --guide=engineering_automotive --step=1 --verdict=passed --evidence=FR-2",
        "add-record guide-step Lamp --guide=engineering_automotive --step=3 --verdict=passed --evidence=CP-1",
        "add-record guide-step Lamp --guide=engineering_automotive --step=4 --verdict=passed",
    ] {
        run_ok(&mut app, line);
    }
    let guides = shown(&mut app, "guides");
    assert!(guides.contains("2 of 7"), "{guides}");
    assert!(guides.contains("not complete"), "{guides}");
    assert!(guides.contains("no evidence"), "{guides}");
    assert!(
        guides.contains("step 3 Geometry, BOM, DFMEA and control plan, while step 2 is not done"),
        "{guides}"
    );
    let refused = run_rejected(
        &mut app,
        "add-record guide-step Lamp --guide=business_agile --step=6",
    );
    assert!(refused.contains("from 1 to 5"), "{refused}");
    run_rejected(&mut app, "add-record guide-step Lamp --step=1.5");
}

#[test]
fn what_is_made_for_a_recipient_holds_only_what_that_one_may_be_sent() {
    let mut app = DemoApp::new();
    let send = |app: &mut DemoApp, line: &str| {
        cli::run_command(app, &cli::split_command_line(line).unwrap())
    };
    let first =
        |app: &mut DemoApp, page: &str| app.page(page, None).unwrap().tables[0].rows[0].id.clone();
    run_ok(&mut app, "add-record supplier \"Shown Supplier\"");
    let shown = first(&mut app, "suppliers");
    run_ok(&mut app, "add-record supplier \"Secret Supplier\"");
    run_ok(&mut app, "add-record supplier \"Forgotten Supplier\"");
    let ids = app.page("suppliers", None).unwrap().tables[0]
        .rows
        .iter()
        .map(|row| row.id.clone())
        .collect::<Vec<_>>();
    let (secret, forgotten) = (ids[1].clone(), ids[2].clone());
    run_ok(
        &mut app,
        &format!("add-record classification {shown} --level=public"),
    );
    run_ok(
        &mut app,
        &format!("add-record classification {secret} --level=trade_secret"),
    );

    // Who it is for has to be said, and only a known recipient is taken.
    let without = send(&mut app, "report page suppliers");
    assert_eq!(without.exit_code, 2);
    assert!(
        without.stderr.contains("needs --for="),
        "{}",
        without.stderr
    );
    let unknown = send(&mut app, "report page suppliers --for=everyone");
    assert!(
        unknown.stderr.contains("nothing is made for"),
        "{}",
        unknown.stderr
    );

    // Each recipient gets the records of the levels allowed to it, and no others.
    let names = |app: &mut DemoApp, to: &str| {
        let (json, _) = app.sending_to(to, |app| app.export_container()).unwrap();
        ["Shown", "Secret", "Forgotten"]
            .into_iter()
            .filter(|name| json.contains(&format!("{name} Supplier")))
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&mut app, "owner"), ["Shown", "Secret", "Forgotten"]);
    // Not classified counts as internal.
    assert_eq!(names(&mut app, "inside"), ["Shown", "Forgotten"]);
    assert_eq!(names(&mut app, "partner"), ["Shown"]);
    assert_eq!(names(&mut app, "outside"), ["Shown"]);
    // Nothing is missing afterwards.
    assert_eq!(app.page("suppliers", None).unwrap().tables[0].rows.len(), 3);

    // The history and the one HTML file hold no more than the container.
    let (html, _) = app.sending_to("outside", |app| app.export_html()).unwrap();
    assert!(html.contains("Shown Supplier"));
    assert!(!html.contains("Secret Supplier") && !html.contains("Forgotten Supplier"));
    assert!(html.contains("Made for: outside. Records left out by their classification: 2."));

    // A file says who it was made for, and a record that is left out says why.
    let file = std::env::temp_dir().join(format!("open-eqms-for-{}.pdf", std::process::id()));
    let said = send(
        &mut app,
        &format!(
            "report page suppliers --file={} --for=partner",
            file.display()
        ),
    );
    assert_eq!(said.exit_code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("Made for: partner."),
        "{}",
        said.stdout
    );
    let text = pdf_text(&std::fs::read(&file).unwrap());
    assert!(text.contains("Shown Supplier"), "{text}");
    assert!(!text.contains("Secret Supplier"), "{text}");
    assert!(text.contains("Made for: partner."), "{text}");
    std::fs::remove_file(&file).ok();
    let refused = send(
        &mut app,
        &format!("make-outgoing questionnaire {forgotten} --for=outside"),
    );
    assert_eq!(refused.exit_code, 1);
    assert!(
        refused
            .stderr
            .contains("is classified not classified: it is not made for outside"),
        "{}",
        refused.stderr
    );

    // The latest classification holds; a classification is added, never corrected; only a
    // record that is here is classified, and an AI does not do it.
    run_ok(
        &mut app,
        &format!("add-record classification {secret} --level=external --reason=released"),
    );
    assert_eq!(names(&mut app, "partner"), ["Shown", "Secret"]);
    let mark = first(&mut app, "classification");
    assert!(
        run_rejected(&mut app, &format!("set-record {mark} --level=public"))
            .contains("enter a new one")
    );
    assert!(
        run_rejected(&mut app, "add-record classification q-9999 --level=public")
            .contains("not a record here")
    );
    assert!(
        run_rejected(&mut app, &format!("add-record classification {shown}"))
            .contains("--level is required")
    );
    let line = format!("add-record classification {forgotten} --level=public");
    assert!(crate::session::ai_refusal(&app, &line).is_some());

    // A classification goes with its record into another program, and names it there.
    let (json, _) = app
        .sending_to("partner", |app| app.export_container())
        .unwrap();
    let mut there = DemoApp::new();
    run_ok(&mut there, "add-record supplier \"Already Here\"");
    for command in crate::container_import::commands_of_text(&json).unwrap() {
        let output = cli::run_command(&mut there, &command);
        assert_eq!(output.exit_code, 0, "{command:?}: {}", output.stderr);
    }
    let (again, _) = there
        .sending_to("partner", |app| app.export_container())
        .unwrap();
    assert!(again.contains("Shown Supplier") && again.contains("Secret Supplier"));
    assert!(!again.contains("Already Here"), "{again}");
}

#[test]
fn a_connected_ai_is_not_shown_what_is_classified_to_stay_with_few() {
    let path = temp_journal_path("ai-classified");
    let _ = std::fs::remove_file(&path);
    let journal = journal::Journal::at(path.clone());
    let mut app = DemoApp::new();
    app.set_ai_lead(true);
    let person = |app: &mut DemoApp, line: &str| {
        let (said, ok) = session::run_line(app, &journal, line);
        assert!(ok, "{line}: {said}");
        said
    };
    let ai = |app: &mut DemoApp, line: &str| session::run_line_for_ai(app, &journal, line);
    person(&mut app, "add-record supplier \"Shown Supplier\"");
    person(&mut app, "add-record supplier \"Secret Supplier\"");
    person(&mut app, "add-requirement \"Secret alloy recipe\"");
    let ids = |app: &mut DemoApp, page: &str| {
        app.page(page, None).unwrap().tables[0]
            .rows
            .iter()
            .map(|row| row.id.clone())
            .collect::<Vec<_>>()
    };
    let secret = ids(&mut app, "suppliers")[1].clone();
    let recipe = ids(&mut app, "requirements")[0].clone();

    // With nothing classified the AI reads everything, as before.
    assert!(ai(&mut app, "page suppliers")
        .told
        .contains("Secret Supplier"));
    for id in [&secret, &recipe] {
        person(
            &mut app,
            &format!("add-record classification {id} --level=trade_secret"),
        );
    }
    let read = ai(&mut app, "page suppliers");
    assert!(read.ok, "{}", read.told);
    assert!(read.told.contains("Shown Supplier"), "{}", read.told);
    assert!(!read.told.contains("Secret Supplier"), "{}", read.told);
    let brief = app.for_ai(|app| app.ai_brief()).unwrap();
    assert!(!brief.contains("alloy recipe"), "{brief}");
    // The person still reads all of it.
    assert!(person(&mut app, "page suppliers").contains("Secret Supplier"));
    assert!(app.ai_brief().unwrap().contains("alloy recipe"));

    // It cannot name a hidden record, make a copy of everything, or learn one from a refusal.
    let touch = ai(&mut app, &format!("set-record {secret} --country=Nowhere"));
    assert!(
        !touch.ok && touch.told.contains("is not shown to an AI"),
        "{}",
        touch.told
    );
    for line in ["export-database all.db", "export-html all.html --for=owner"] {
        let run = ai(&mut app, line);
        assert!(
            !run.ok && run.told.contains("the person makes it"),
            "{line}: {}",
            run.told
        );
    }
    let taken = ai(&mut app, "add-record supplier \"secret supplier\"");
    assert!(!taken.ok, "{}", taken.told);
    assert!(taken.shown.contains("already"), "{}", taken.shown);
    assert!(taken.told.contains("lines left out"), "{}", taken.told);
    assert!(!taken.told.contains("already"), "{}", taken.told);

    // What it may record it records, on the whole of the records.
    let before = app.history_last_position();
    let added = ai(&mut app, "add-requirement \"Water below 30 C\"");
    assert!(added.ok, "{}", added.told);
    assert!(app.history_last_position() > before);
    assert_eq!(ids(&mut app, "requirements").len(), 2);
    let _ = std::fs::remove_file(&path);
}

/// The commands of a journal, without the entries that say when they were done.
fn without_times(journal: &crate::journal::Journal) -> Vec<Vec<String>> {
    let mut entries = journal.load().unwrap();
    entries.retain(|entry| entry[0] != crate::journal::TIME_ENTRY);
    entries
}

#[test]
fn what_was_done_keeps_its_time_and_is_kept_beside_the_journal() {
    let folder = std::env::temp_dir().join(format!("open-eqms-kept-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("records.journal");
    let journal = crate::journal::Journal::at(path.clone());
    let database = crate::kept::path_of(&path);

    let mut app = DemoApp::new();
    for line in [
        "define-level System 1",
        "add-record skill Ana --skill=Drying --level=3",
    ] {
        let (said, ok) = crate::session::run_line(&mut app, &journal, line);
        assert!(ok, "{said}");
    }
    // Looking at a page in between must not move any clock that a replay does not move.
    app.page("home", None).unwrap();
    let (said, ok) = crate::session::run_line(
        &mut app,
        &journal,
        "add-record skill Bo --skill=Drying --level=2",
    );
    assert!(ok, "{said}");
    let marks = app.fact_marks();
    assert!(marks.0 > 0 && marks.1 > 0, "{marks:?}");
    let written = app.facts_after((0, 0)).unwrap();
    assert!(database.is_file());
    let year = &crate::clock::machine_time()[..4];
    for record in &written.transactions {
        assert!(record.edit_timestamp.as_str().starts_with(year));
    }

    // Opened again: the same times, the same records, nothing to tell.
    let mut again = DemoApp::new();
    crate::session::replay_journal(&mut again, &journal).unwrap();
    assert_eq!(again.facts_after((0, 0)).unwrap(), written);
    assert_eq!(
        crate::kept::open(&mut again, &journal),
        Vec::<String>::new()
    );

    // The database is gone: made again, and said.
    std::fs::remove_file(&database).unwrap();
    let told = crate::kept::open(&mut again, &journal);
    assert!(
        told.len() == 1 && told[0].contains("made from the journal"),
        "{told:?}"
    );

    // Somebody changes the times in the journal (the first entry names the journal and is
    // left): the kept records stand, and it is said.
    let text = std::fs::read_to_string(&path).unwrap();
    let changed: String = text
        .lines()
        .enumerate()
        .map(|(at, line)| {
            if at > 0 && line.starts_with("@time\t") {
                "@time\t2030-01-01T00:00:00Z\n".to_owned()
            } else {
                format!("{line}\n")
            }
        })
        .collect();
    assert!(changed.contains("2030-01-01"));
    std::fs::write(&path, &changed).unwrap();
    let mut other = DemoApp::new();
    let journal = crate::journal::Journal::at(path.clone());
    crate::session::replay_journal(&mut other, &journal).unwrap();
    let told = crate::kept::open(&mut other, &journal);
    assert!(
        told.iter().any(|line| line.contains("the kept ones stand")),
        "{told:?}"
    );
    assert_eq!(
        other.facts_after((0, 0)).unwrap().transactions,
        written.transactions
    );

    // Another journal under the same name: the database is set aside, not written over.
    std::fs::write(&path, "define-level\tOther\t1\n").unwrap();
    let journal = crate::journal::Journal::at(path);
    let mut fresh = DemoApp::new();
    crate::session::replay_journal(&mut fresh, &journal).unwrap();
    let told = crate::kept::open(&mut fresh, &journal);
    assert!(
        told.iter().any(|line| line.contains("set aside as")),
        "{told:?}"
    );
    assert!(folder.join("records.set-aside-1.db").is_file());
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn what_is_past_its_date_is_listed_until_it_is_finished() {
    let mut app = DemoApp::new();
    for line in [
        "add-record capa Seal --due=2026-03-01 --owner=Ana",
        "add-record capa Cap --due=2026-05-20",
        "add-record capa Far --due=2027-01-01",
        "add-record supplier Acme --next=2026-01-15",
        "add-record certification Welding --skill=Welding --result=passed --next=2026-02-01",
        "add-record certification Welding --skill=Welding --result=passed --next=2027-02-01",
    ] {
        run_ok(&mut app, line);
    }
    app.set_today("2026-05-10");
    let cell = |page: &crate::view_model::Page, table: usize| -> String {
        format!("{:?}", page.tables[table].rows)
    };
    let page = app.page("duedates", None).unwrap();
    let (late, soon) = (cell(&page, 0), cell(&page, 1));
    for expected in ["Seal", "70 late", "Ana", "Acme", "115 late"] {
        assert!(late.contains(expected), "{expected}: {late}");
    }
    assert!(soon.contains("Cap") && soon.contains("in 10"), "{soon}");
    // The later certificate replaces the earlier one.
    assert!(!late.contains("Welding") && !soon.contains("Welding"));
    assert!(!late.contains("Far") && !soon.contains("Far"));
    assert!(format!("{:?}", page.findings).contains("nobody named"));

    // Finished: gone from the list.
    let seal = page.tables[0]
        .rows
        .iter()
        .find(|row| format!("{:?}", row.cells).contains("Seal"))
        .unwrap()
        .id
        .clone();
    let picked = app.page("duedates", Some(&seal)).unwrap();
    assert!(picked
        .detail
        .is_some_and(|detail| detail.title.contains(&seal)));
    run_ok(&mut app, &format!("set-record-status {seal} closed"));
    let page = app.page("duedates", None).unwrap();
    assert!(!cell(&page, 0).contains("Seal"));

    // A day can be asked for, and a report names the day it was made on.
    let ahead = app.page("duedates", Some("2027-01-15")).unwrap();
    assert!(cell(&ahead, 0).contains("Far"));
    let (_, report) = app.report("page", "duedates", None).unwrap();
    let (source, _) = crate::pdf::trace_in(&report).unwrap();
    assert!(source.contains("2026-05-10"), "{source}");
    app.set_today("2026-09-01");
    assert_eq!(app.report_of_source(&source).unwrap(), report);
}

#[test]
fn a_business_case_is_put_together_from_the_records_in_five_cases() {
    let folder = std::env::temp_dir().join(format!("open-eqms-case-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let mut app = DemoApp::new();
    for line in [
        "add-record project Housing --owner=Person-A",
        "add-record cost-model Housing --material=2 --labour=1 --price=8 --fixed=1000 --volume=500",
    ] {
        run_ok(&mut app, line);
    }
    app.make_documents(&folder.to_string_lossy(), Some("business_case"))
        .unwrap();
    let file = folder
        .join("00_Project_Management")
        .join("Business_Case.md");
    let text = std::fs::read_to_string(&file).unwrap();
    let mut from = 0;
    for case in [
        "## Strategic case",
        "## Economic case",
        "## Commercial case",
        "## Financial case",
        "## Management case",
    ] {
        let at = text[from..]
            .find(case)
            .unwrap_or_else(|| panic!("{case} is missing or out of order\n{text}"));
        from += at;
    }
    // 1000 / (8 - 3) = 200 pieces, taken from the records; what is not entered is said.
    for expected in [
        "| 200 |",
        "pays off",
        "without machine, overheads",
        "estimates",
        "Nothing recorded yet.",
    ] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }
    assert!(file.with_extension("pdf").is_file());
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn documents_that_leave_the_company_hold_only_what_the_receiver_is_meant_to_read() {
    let folder = std::env::temp_dir().join(format!("open-eqms-outgoing-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let name = folder.to_string_lossy().replace('\\', "/");
    let mut app = DemoApp::new();
    let first_of =
        |app: &mut DemoApp, page: &str| app.page(page, None).unwrap().tables[0].rows[0].id.clone();
    run_ok(
        &mut app,
        "add-record supplier \"Supplier A\" --country=Nowhere --contact=\"Quality desk\" --rating=c --ppm=987",
    );
    let supplier = first_of(&mut app, "suppliers");

    // With nothing to ask for, no request is made.
    let said = run_rejected(
        &mut app,
        &format!("make-outgoing rfq {supplier} --folder={name}"),
    );
    assert!(said.contains("nothing to ask"), "{said}");
    run_ok(
        &mut app,
        &format!("add-record sourcing \"Aluminium bar\" --supplier={supplier} --lead_time=41"),
    );
    run_ok(&mut app, "add-requirement \"Housing wall thickness 3 mm\"");
    run_ok(&mut app, "add-requirement \"Lid snap force 20 N\"");
    run_ok(&mut app, "add-ppap-part P-1 --name=Housing");

    // A part with nothing linked would hand over everything, so it is refused.
    let said = run_rejected(
        &mut app,
        &format!("make-outgoing rfq {supplier} --part=P-1 --folder={name}"),
    );
    assert!(said.contains("nothing is linked to part P-1"), "{said}");
    let wall = first_of(&mut app, "requirements");
    for command in app.link_commands("P-1", &[wall], None).unwrap() {
        assert_eq!(cli::run_command(&mut app, &command).exit_code, 0);
    }
    run_ok(
        &mut app,
        &format!("make-outgoing rfq {supplier} --part=P-1 --quantity=500 --by=2027-02-01 --folder={name}"),
    );
    let request =
        std::fs::read_to_string(folder.join(format!("{}_Request_for_Quotation_P-1.md", supplier)))
            .unwrap();
    for wanted in [
        "| Form | FRM-EX-01 |",
        "Supplier A",
        "Aluminium bar",
        "Housing wall thickness",
        "500",
        "2027-02-01",
        "Price per piece",
    ] {
        assert!(request.contains(wanted), "{wanted}\n{request}");
    }
    // Not the rating of the supplier, its delivery quality, or the requirement of another part.
    for internal in ["987", "Rating", "PPM", "Lid snap force", "| 41 |"] {
        assert!(!request.contains(internal), "{internal}\n{request}");
    }
    assert!(folder
        .join(format!("{}_Request_for_Quotation_P-1.pdf", supplier))
        .is_file());

    run_ok(
        &mut app,
        &format!("make-outgoing questionnaire {supplier} --folder={name}"),
    );
    let questions =
        std::fs::read_to_string(folder.join(format!("{}_Supplier_Questionnaire.md", supplier)))
            .unwrap();
    assert!(questions.contains("| 1 | Legal name"), "{questions}");
    assert!(questions.contains("FRM-EX-02"), "{questions}");
    assert!(!questions.contains("987"), "{questions}");

    // A form classified to stay inside is not made to be sent; a new classification is a
    // recorded change.
    run_ok(
        &mut app,
        "add-record document Questionnaire --code=FRM-EX-02 --kind=form --classification=confidential",
    );
    let line = format!("make-outgoing questionnaire {supplier} --folder={name}");
    let said = run_rejected(&mut app, &line);
    assert!(said.contains("classified confidential"), "{said}");
    let form = first_of(&mut app, "documents");
    run_ok(
        &mut app,
        &format!("set-record {form} --classification=nda_protected"),
    );
    run_ok(&mut app, &line);
    let questions =
        std::fs::read_to_string(folder.join(format!("{}_Supplier_Questionnaire.md", supplier)))
            .unwrap();
    assert!(
        questions.contains("| Classification | nda protected |"),
        "{questions}"
    );

    // A quotation is made from the request of a customer, and never says what the product costs.
    run_ok(
        &mut app,
        "add-record cost-model Housing --material=3.17 --labour=2.29 --price=12.5",
    );
    run_ok(
        &mut app,
        "add-record quotation \"Housing for the pump\" --customer=\"Customer A\" --product=Housing --quantity=500",
    );
    let quotation = first_of(&mut app, "quotations");
    let line = format!("make-outgoing quotation {quotation} --currency=EUR --folder={name}");
    let said = run_rejected(&mut app, &line);
    assert!(said.contains("no price"), "{said}");
    run_ok(&mut app, &format!("set-record {quotation} --price=12.5"));
    let said = run_ok(&mut app, &line);
    assert!(said.contains("feasibility is not assessed"), "{said}");
    let offer =
        std::fs::read_to_string(folder.join(format!("{}_Quotation.md", quotation))).unwrap();
    for wanted in [
        "Customer A",
        "Price per piece (EUR)",
        "| Housing | 500 | 12.50 | 6250 |",
    ] {
        assert!(offer.contains(wanted), "{wanted}\n{offer}");
    }
    for internal in ["3.17", "2.29", "Material", "Margin"] {
        assert!(!offer.contains(internal), "{internal}\n{offer}");
    }
    run_ok(
        &mut app,
        &format!("set-record {quotation} --feasibility=not_feasible"),
    );
    let said = run_rejected(&mut app, &line);
    assert!(said.contains("not feasible"), "{said}");

    // Wrong words are said, and the pages offer the commands.
    for wrong in [
        format!("make-outgoing quotation {supplier}"),
        format!("make-outgoing rfq {supplier} --currency=EUR"),
        format!("make-outgoing rfq {supplier} --by=tomorrow"),
        "make-outgoing order q-0001".to_owned(),
    ] {
        run_rejected(&mut app, &wrong);
    }
    let actions = app.page("suppliers", None).unwrap().actions;
    assert!(actions
        .iter()
        .any(|action| action.command == format!("make-outgoing rfq {supplier}")));
    // In the window and the browser the button asks what goes into the document.
    assert_eq!(
        crate::actions::action_click(&format!("make-outgoing rfq {supplier}")),
        crate::actions::ActionClick::Form("Request for quotation")
    );
    let form = app
        .easy_form(Some(&supplier), "Request for quotation", false)
        .unwrap();
    let part = app
        .page("ppap", None)
        .unwrap()
        .tables
        .iter()
        .find(|table| table.title == "Parts")
        .unwrap()
        .rows[0]
        .id
        .clone();
    let line = form
        .command_line(&[part, "20".to_owned(), String::new(), "owner".to_owned()])
        .unwrap();
    assert!(
        run_ok(&mut app, &format!("{line} --folder={name}")).contains("FRM-EX-01"),
        "{line}"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_recipients_offered_are_the_ones_security_knows() {
    let offered = crate::scenario::recipients().map(|(name, said)| {
        assert!(said.starts_with(&format!("{name}: ")), "{said}");
        name
    });
    assert_eq!(offered, open_eqms_security::Clearance::NAMES);
}

#[test]
fn a_method_and_a_cleaning_are_judged_by_their_own_values_and_criteria() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        "add-record analytical-method Assay --r2=0.998 --recovery_low=98 --recovery_high=102 --rsd=2",
    );
    for (level, value) in [(1, "2.1"), (2, "3.9"), (3, "6.0"), (4, "8.1"), (5, "9.9")] {
        run_ok(
            &mut app,
            &format!(
                "add-record method-result assay --test=linearity --level={level} --value={value}"
            ),
        );
    }
    // Six determinations at one level are a repeatability; three are not an accuracy.
    for value in ["99", "100", "101", "100", "99", "101"] {
        run_ok(
            &mut app,
            &format!(
                "add-record method-result Assay --test=repeatability --level=100 --value={value}"
            ),
        );
    }
    for level in [80, 100, 120] {
        run_ok(
            &mut app,
            &format!(
                "add-record method-result Assay --test=accuracy --level={level} --value={level}"
            ),
        );
    }
    let page = app.page("methodvalidation", None).unwrap();
    let shown = page
        .tables
        .iter()
        .find(|table| table.title == "What the results show")
        .unwrap();
    let row = |test: &str| {
        let row = shown
            .rows
            .iter()
            .find(|row| row.cells[2].plain() == test)
            .unwrap();
        (row.cells[3].plain(), row.cells[6].plain())
    };
    let (fit, verdict) = row("Linearity");
    assert_eq!(verdict, "[met]");
    assert!(
        fit.contains("r² 0.99908, slope 1.98, intercept 0.06, LOD 0.1826, LOQ 0.5533"),
        "{fit}"
    );
    assert_eq!(
        row("Repeatability"),
        ("RSD 0.89 %".to_owned(), "[met]".to_owned())
    );
    assert_eq!(row("Accuracy").1, "[too few values]");

    // 0.5 mg a day, 10 mg dose, 100 kg, 2 g: the dose rule is the lowest, 500 mg.
    run_ok(
        &mut app,
        "add-record cleaning-limit Mixer --cleaned=A --following=B --pde=0.5 --previous_dose=10 --batch=100 --dose=2 --surface=100000 --swab=25",
    );
    for (position, found) in [("Blade", 80), ("Valve", 120)] {
        run_ok(
            &mut app,
            &format!("add-record cleaning-sample {position} --changeover=mixer --found={found}"),
        );
    }
    let carry = |app: &mut DemoApp| {
        let page = app.page("cleaningvalidation", None).unwrap();
        let table = page
            .tables
            .iter()
            .find(|table| table.title == "Carryover allowed")
            .unwrap();
        table.rows[0]
            .cells
            .iter()
            .map(crate::view_model::Cell::plain)
            .collect::<Vec<_>>()
    };
    let found = carry(&mut app);
    assert_eq!(
        &found[4..],
        ["25000", "500", "1000", "500", "125", "2", "0", "[within]"]
    );
    // A swab that picks up 80 % of what is there: 120 found is 150 on the surface.
    run_ok(
        &mut app,
        "add-record cleaning-sample Seal --changeover=Mixer --found=120 --recovery=80",
    );
    assert_eq!(&carry(&mut app)[9..], ["3", "1", "[over the limit]"]);
    // A swab that is clicked shows the changeover it belongs to, not the first one.
    run_ok(
        &mut app,
        "add-record cleaning-limit Tank --cleaned=C --following=D --batch=50 --dose=1 --surface=5000 --swab=25",
    );
    run_ok(
        &mut app,
        "add-record cleaning-sample Drain --changeover=Tank --found=1",
    );
    let tank = app.page("cleaningsamples", None).unwrap().tables[0]
        .rows
        .iter()
        .find(|row| row.cells.iter().any(|cell| cell.plain() == "Drain"))
        .unwrap()
        .id
        .clone();
    let picked = app.page("cleaningvalidation", Some(&tank)).unwrap();
    assert!(picked
        .tables
        .iter()
        .any(|table| table.title == "Swabs: Tank"));
}

#[test]
fn a_process_is_followed_through_design_qualification_and_verification() {
    let mut app = DemoApp::new();
    for line in QUALITY_SCENARIO.lines() {
        run_ok(&mut app, line);
    }
    run_ok(&mut app, "add-record validated-process Quenching --cpk=1.0");
    let process = app.page("processvalidation", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    let cells = |app: &mut DemoApp, title: &str| {
        let page = app.page("processvalidation", None).unwrap();
        page.tables
            .iter()
            .find(|table| table.title == title)
            .unwrap()
            .rows
            .iter()
            .map(|row| {
                row.cells
                    .iter()
                    .map(crate::view_model::Cell::plain)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    };
    let state = |app: &mut DemoApp| cells(app, "Where each process stands")[0][6].clone();
    assert_eq!(state(&mut app), "[design: name what is critical]");
    run_ok(
        &mut app,
        &format!("add-record process-parameter \"Water temperature\" --process={process} --kind=process_parameter --characteristic=\"water temperature\""),
    );
    run_ok(
        &mut app,
        &format!(
            "add-record process-parameter Hardness --process={process} --kind=quality_attribute"
        ),
    );
    assert_eq!(state(&mut app), "[qualification: 0 of 3]");
    let batch = |app: &mut DemoApp, name: &str, date: &str, outcome: &str| {
        run_ok(
            app,
            &format!("add-record qualification-batch {name} --process={process} --date={date} --outcome={outcome}"),
        );
    };
    batch(&mut app, "B1", "2026-03-01", "passed");
    batch(&mut app, "B2", "2026-03-02", "failed");
    batch(&mut app, "B3", "2026-03-03", "passed");
    batch(&mut app, "B4", "2026-03-04", "passed");
    // A batch before a failed one does not count; a pending one breaks nothing.
    batch(&mut app, "B6", "2026-03-06", "pending");
    assert_eq!(state(&mut app), "[qualification: 2 of 3]");
    batch(&mut app, "B5", "2026-03-05", "passed");
    assert_eq!(state(&mut app), "[no values to verify]");
    let record = |app: &mut DemoApp, value: f64| {
        run_ok(
            app,
            &format!("record-value q-0012 {value} --basis=measured --reference=thermocouple"),
        );
    };
    let steady = |at: usize| 25.0 + [0.4, -0.3, 0.1, -0.2][at % 4];
    for at in 0..30 {
        record(&mut app, steady(at));
    }
    // As on the SPC pages, an index from few values is not yet a verdict.
    assert_eq!(state(&mut app), "[more values needed]");
    for at in 30..100 {
        record(&mut app, steady(at));
    }
    assert_eq!(state(&mut app), "[verified]");
    let critical = cells(&mut app, "Critical attributes and parameters");
    assert_eq!(critical[0][4], "100");
    assert_eq!(critical[0][8], "[in control]");
    assert_eq!(critical[1][8], "[no values]");
    record(&mut app, 31.0);
    assert_eq!(state(&mut app), "[look at 1 of 1]");
    assert_eq!(
        cells(&mut app, "Critical attributes and parameters")[0][8],
        "[outside limits]"
    );
    // Every row picks its process, so a click never leaves the page.
    let page = app.page("processvalidation", None).unwrap();
    for table in &page.tables {
        for row in &table.rows {
            assert!(app.page("processvalidation", Some(&row.id)).is_ok());
        }
    }
}

#[test]
fn a_computerized_system_is_asked_for_what_its_risk_needs() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        "add-record computerized-system \"Label printer\" --risk=low --version=2.0 --next=2000-01-01",
    );
    let system = app.page("systemvalidation", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    let cells = |app: &mut DemoApp| {
        let page = app.page("systemvalidation", None).unwrap();
        page.tables
            .iter()
            .find(|table| table.title == "Evidence of each system")
            .unwrap()
            .rows[0]
            .cells
            .iter()
            .map(crate::view_model::Cell::plain)
            .collect::<Vec<_>>()
    };
    let done = |app: &mut DemoApp, activity: &str, date: &str, rest: &str| {
        run_ok(
            app,
            &format!("add-record system-assurance Done --system={system} --activity={activity} --date={date} {rest}"),
        );
    };
    assert_eq!(
        cells(&mut app)[3],
        "[to do: requirements, risk assessment, testing]"
    );
    done(&mut app, "requirements", "2026-01-10", "--outcome=passed");
    done(
        &mut app,
        "risk_assessment",
        "2026-01-11",
        "--outcome=passed",
    );
    // For a low impact the supplier's assessment serves as the testing.
    done(
        &mut app,
        "supplier_assessment",
        "2026-01-12",
        "--outcome=passed --version=2.0",
    );
    assert_eq!(cells(&mut app)[3], "[review overdue]");
    run_ok(&mut app, &format!("set-record {system} --next=2999-01-01"));
    assert_eq!(cells(&mut app)[3], "[evidence complete]");
    // A change after the test is said, and so is a version no test was made of.
    done(&mut app, "change", "2026-02-01", "");
    assert_eq!(cells(&mut app)[3], "[changed since tested]");
    assert!(cells(&mut app)[5].contains("change 2026-02-01"));
    run_ok(&mut app, &format!("set-record {system} --version=3.0"));
    assert_eq!(cells(&mut app)[3], "[to do: testing]");
    assert!(cells(&mut app)[5].contains("version 3.0 is not tested"));
    // A higher impact asks for scripted testing, an approval, and what records need.
    run_ok(
        &mut app,
        &format!("set-record {system} --risk=high --electronic_records=yes"),
    );
    done(
        &mut app,
        "scripted_testing",
        "2026-03-01",
        "--outcome=failed --version=3.0",
    );
    assert_eq!(cells(&mut app)[3], "[failed: scripted testing]");
    done(
        &mut app,
        "scripted_testing",
        "2026-03-05",
        "--outcome=passed --version=3.0",
    );
    assert_eq!(
        cells(&mut app)[3],
        "[to do: release approval, audit trail and access, restore test]"
    );
    for activity in ["release_approval", "audit_trail_and_access", "restore_test"] {
        done(&mut app, activity, "2026-03-06", "--outcome=passed");
    }
    assert_eq!(cells(&mut app)[3], "[evidence complete]");
    assert_eq!(cells(&mut app)[5], "");
    run_ok(&mut app, &format!("set-record-status {system} retired"));
    assert_eq!(cells(&mut app)[3], "[retired]");
}

#[test]
fn oee_is_counted_from_shifts_stops_scrap_and_what_is_entered() {
    let mut app = DemoApp::new();
    run_ok(&mut app, "add-equipment \"Press 4\"");
    let machine = app.page("objecttimeline", None).unwrap().tables[0].rows[0]
        .id
        .strip_prefix("machine~")
        .unwrap()
        .to_owned();
    run_ok(
        &mut app,
        &format!("add-production-order \"Covers\" --product=Cover --quantity=50000 --due=2026-12-31 --machine={machine}"),
    );
    let order = app.page("production", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    run_ok(
        &mut app,
        &format!(
            "report-shift {order} --date=2026-12-01 --shift=1 --outcome=realised --quantity=19271"
        ),
    );
    run_ok(
        &mut app,
        &format!("report-scrap {order} 423 --reason=process --date=2026-12-01"),
    );
    for (minutes, reason) in [(30, "planned_stop"), (47, "breakdown")] {
        run_ok(
            &mut app,
            &format!("report-downtime {machine} {minutes} --reason={reason} --date=2026-12-01"),
        );
    }
    let cells = |app: &mut DemoApp, title: &str| {
        let page = app.page("oee", None).unwrap();
        page.tables
            .iter()
            .find(|table| table.title == title)
            .map(|table| {
                table
                    .rows
                    .iter()
                    .map(|row| {
                        row.cells
                            .iter()
                            .map(crate::view_model::Cell::plain)
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    // Without a shift length there is no planned time, and so no figure.
    let days = cells(&mut app, "Day by day");
    assert_eq!(days[0][10], "");
    assert!(
        days[0][11].contains("no shift length is entered"),
        "{days:?}"
    );
    run_ok(
        &mut app,
        "add-record oee-standard \"press 4\" --shift_minutes=480 --break_minutes=30 --cycle_seconds=1",
    );
    // 480 - 30 - 30 = 420 planned, 373 running.
    assert_eq!(
        cells(&mut app, "Each machine")[0],
        ["Press 4", "1 of 1", "88.8%", "86.1%", "97.8%", "74.8%"]
    );
    let lost = cells(&mut app, "Where the planned time went");
    assert_eq!(lost[0][1..3], ["slower than the ideal cycle", "52"]);
    assert_eq!(lost[1][1..3], ["stopped: breakdown", "47"]);
    assert_eq!(lost[2][1..3], ["scrapped pieces", "7"]);
    // A shift without its pieces leaves its day out of the sum, and says why.
    run_ok(
        &mut app,
        &format!("report-shift {order} --date=2026-12-02 --shift=1 --outcome=partial"),
    );
    run_ok(
        &mut app,
        &format!("report-downtime {machine} 20 --reason=other --date=2026-12-03"),
    );
    run_ok(&mut app, &format!("report-scrap {order} 5 --reason=other"));
    assert_eq!(cells(&mut app, "Each machine")[0][1], "1 of 2");
    let page = app.page("oee", None).unwrap();
    let left = page
        .findings
        .iter()
        .find(|finding| finding.title == "Not counted")
        .unwrap()
        .items
        .join("\n");
    assert!(left.contains("scrap reports without a date: 1"), "{left}");
    assert!(left.contains("Press 4, 2026-12-03"), "{left}");
    // Picking a row of a computed table stays on the page.
    let row = page
        .tables
        .iter()
        .find(|table| table.title == "Each machine")
        .unwrap()
        .rows[0]
        .id
        .clone();
    assert!(app.page("oee", Some(&row)).is_ok());
    assert!(app.page("oee", Some(&machine)).is_ok());
    run_rejected(
        &mut app,
        &format!("report-scrap {order} 5 --reason=other --date=tomorrow"),
    );
}

#[test]
fn qualification_stands_stage_by_stage_and_says_what_happened_since() {
    let mut app = DemoApp::new();
    let stands = |app: &mut DemoApp| {
        let page = app.page("qualification", None).unwrap();
        page.tables
            .iter()
            .find(|table| table.title == "Where each subject stands")
            .unwrap()
            .rows
            .iter()
            .map(|row| {
                row.cells
                    .iter()
                    .skip(1)
                    .map(crate::view_model::Cell::plain)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    };
    let stage = |app: &mut DemoApp, stage: &str, date: &str, outcome: &str| {
        run_ok(
            app,
            &format!("add-record qualification \"Press 4\" --kind=equipment --stage={stage} --date={date} --outcome={outcome}"),
        );
    };
    stage(&mut app, "dq", "2026-01-10", "passed");
    stage(&mut app, "iq", "2026-02-10", "passed");
    stage(&mut app, "oq", "2026-03-10", "failed");
    assert_eq!(stands(&mut app)[0][5], "[failed: OQ]");
    stage(&mut app, "oq", "2026-03-20", "passed");
    assert_eq!(stands(&mut app)[0][5], "[to do: PQ]");
    stage(&mut app, "pq", "2026-04-10", "passed");
    assert_eq!(
        stands(&mut app)[0][..7],
        [
            "Press 4",
            "2026-01-10",
            "2026-02-10",
            "2026-03-20",
            "2026-04-10",
            "[qualified]",
            ""
        ]
    );
    // A repair before the last stage asks for nothing; one after it does, and so do a failed
    // calibration and an implemented change of the same name.
    run_ok(&mut app, "add-equipment \"Press 4\"");
    let machine = app.page("objecttimeline", None).unwrap().tables[0].rows[0]
        .id
        .strip_prefix("machine~")
        .unwrap()
        .to_owned();
    for (date, kind) in [
        ("2026-04-01", "corrective"),
        ("2026-05-01", "corrective"),
        ("2026-06-01", "preventive"),
    ] {
        run_ok(
            &mut app,
            &format!("add-maintenance Seal --machine={machine} --kind={kind} --planned={date}"),
        );
    }
    run_ok(
        &mut app,
        "add-calibration \"press 4\" --date=2026-07-01 --next=2027-07-01 --result=fail",
    );
    run_ok(
        &mut app,
        "add-record engineering-change \"New platen\" --part=\"Press 4\" --due=2026-08-01",
    );
    let change = app.page("engineeringchanges", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    run_ok(&mut app, &format!("set-record-status {change} implemented"));
    let since = stands(&mut app)[0][6].clone();
    assert!(
        since.contains("corrective maintenance 2026-05-01"),
        "{since}"
    );
    assert!(
        !since.contains("2026-04-01") && !since.contains("2026-06-01"),
        "{since}"
    );
    assert!(since.contains("failed calibration 2026-07-01"), "{since}");
    assert!(
        since.contains("change due 2026-08-01 implemented"),
        "{since}"
    );
    let page = app.page("qualification", None).unwrap();
    assert!(page
        .findings
        .iter()
        .any(|finding| finding.title == "Consider qualifying again"));
    // Doing the last stage again answers it; an earlier stage redone alone is told.
    stage(&mut app, "pq", "2026-09-01", "passed");
    assert_eq!(stands(&mut app)[0][6], "");
    stage(&mut app, "iq", "2026-10-01", "passed");
    assert_eq!(stands(&mut app)[0][5], "[OQ is older than IQ]");
    // A person's qualification does not go through these stages.
    run_ok(
        &mut app,
        "add-record qualification \"Operator A\" --kind=person --stage=dq",
    );
    assert_eq!(stands(&mut app).len(), 1);
}

#[test]
fn a_time_line_across_areas_follows_a_line_a_product_a_work_order_and_a_machine() {
    let mut app = DemoApp::new();
    let empty = app.page("objecttimeline", None).unwrap();
    assert!(empty.findings[0].title.starts_with("Nothing to follow yet"));
    run_ok(&mut app, "add-equipment \"Press 4\"");
    let listed = app.page("objecttimeline", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    let machine = listed
        .strip_prefix("machine~")
        .expect("the machine")
        .to_owned();
    run_ok(
        &mut app,
        &format!("add-production-order \"Run A\" --product=Housing --quantity=100 --due=2026-12-20 --machine={machine} --work-order=WO-1 --line=\"Line 1\" --start=2026-11-02"),
    );
    run_ok(
        &mut app,
        &format!("add-maintenance \"Seal change\" --machine={machine} --kind=corrective --planned=2026-12-01"),
    );
    run_ok(
        &mut app,
        "add-claim \"Leak at the seam\" --customer=Customer-A --received=2026-12-10 --work-order=wo-1 --product=Lid",
    );
    let things = app.page("objecttimeline", None).unwrap().tables[0].clone();
    let id = |kind: &str| {
        things
            .rows
            .iter()
            .find(|row| row.id.starts_with(&format!("{kind}~")))
            .unwrap_or_else(|| panic!("no {kind}: {things:?}"))
            .id
            .clone()
    };
    let events = |app: &mut DemoApp, select: &str| {
        let page = app.page("objecttimeline", Some(select)).unwrap();
        let table = page
            .tables
            .iter()
            .find(|table| table.title.starts_with("Events"))
            .unwrap();
        table
            .rows
            .iter()
            .map(|row| (row.cells[2].plain(), row.cells[4].plain(), row.id.clone()))
            .collect::<Vec<_>>()
    };
    let said = |found: &[(String, String, String)], what: &str| {
        found
            .iter()
            .find(|(text, _, _)| text.contains(what))
            .map(|(_, why, _)| why.clone())
    };
    // The machine: its order, its maintenance and the claim of its work order, newest first.
    let of_machine = events(&mut app, &id("machine"));
    assert_eq!(said(&of_machine, "Run A").as_deref(), Some("same machine"));
    assert_eq!(
        said(&of_machine, "Seal change").as_deref(),
        Some("same machine")
    );
    assert_eq!(
        said(&of_machine, "Leak").as_deref(),
        Some("same work order")
    );
    assert!(of_machine[0].0.contains("Leak"), "{of_machine:?}");
    // Every month from the first event to the last has its bar, also one with nothing in it.
    let chart = app
        .page("objecttimeline", Some(&id("machine")))
        .unwrap()
        .charts
        .remove(0);
    assert_eq!(chart.labels, ["2026-11", "2026-12"]);
    // The line and the work order find the same order and the machine it ran on.
    for kind in ["line", "workorder"] {
        let found = events(&mut app, &id(kind));
        assert!(said(&found, "Run A").is_some(), "{kind}: {found:?}");
        assert!(said(&found, "Seal change").is_some(), "{kind}: {found:?}");
    }
    // A lane alone, and one event with its day.
    let lane = events(&mut app, &format!("{}~maintenance", id("machine")));
    assert_eq!(lane.len(), 1, "{lane:?}");
    assert_eq!(
        events(&mut app, &format!("{}~all", id("machine"))),
        of_machine
    );
    let picked = app
        .page("objecttimeline", Some(&of_machine[0].2))
        .unwrap()
        .detail
        .expect("the event");
    assert!(picked.title.contains("Leak"), "{}", picked.title);
    assert!(app.page("objecttimeline", Some("line~q-9999")).is_err());
    assert!(app
        .page("objecttimeline", Some(&format!("{}~weather", id("line"))))
        .is_err());
}

#[test]
fn a_shipment_is_judged_by_its_readings_validations_and_decision() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        "add-record shipment \"Lot 7\" --route=North --packaging=\"Box 30\"",
    );
    let shipment = app.page("transport", None).unwrap().tables[0].rows[0]
        .id
        .clone();
    let line = |app: &mut DemoApp| {
        let page = app.page("coldchain", None).unwrap();
        page.tables
            .iter()
            .find(|table| table.title == "Each shipment")
            .unwrap()
            .rows[0]
            .cells
            .iter()
            .map(crate::view_model::Cell::plain)
            .collect::<Vec<_>>()
    };
    let reading = |app: &mut DemoApp, name: &str, measured: &str, hours: &str| {
        run_ok(
            app,
            &format!("add-record transport-condition {name} --shipment={shipment} --lower=2 --upper=8 --measured={measured} --hours={hours}"),
        );
    };
    reading(&mut app, "R1", "5", "1");
    assert_eq!(line(&mut app)[1], "[within limits]");
    assert_eq!(
        line(&mut app)[7],
        "packaging not validated; route not validated"
    );
    run_ok(&mut app, "add-record transport-validation \"box 30\" --kind=packaging_qualification --date=2026-01-10 --outcome=passed --hours=24");
    run_ok(&mut app, "add-record transport-validation North --kind=route_risk --date=2026-01-10 --outcome=passed --next=2000-01-01");
    reading(&mut app, "R2", "11.5", "30");
    assert_eq!(
        line(&mut app),
        [
            "Lot 7",
            "[excursion: decide]",
            "2",
            "1",
            "5",
            "11.5",
            "30",
            "longer than the packaging is validated for (24 h); route validation out of date",
        ]
    );
    run_ok(
        &mut app,
        &format!("add-record excursion-assessment A1 --shipment={shipment} --decision=release"),
    );
    assert_eq!(line(&mut app)[1], "[excursion, released]");
    let page = app.page("coldchain", None).unwrap();
    assert!(page
        .findings
        .iter()
        .any(|finding| finding.title == "Released without a reason or who decided"));
}

#[test]
fn the_dashboard_counts_what_the_pages_of_the_records_show() {
    let mut app = DemoApp::new();
    run_ok(
        &mut app,
        "add-claim \"Soft parts\" --customer=C-1 --received=2026-10-01",
    );
    let page = app.page("dashboard", None).unwrap();
    let records = &page.charts[0];
    let claims = records.labels.iter().position(|label| label == "Claims");
    assert_eq!(records.bars[0].values[claims.unwrap()], 1.0);
    assert_eq!(records.bars[1].values[claims.unwrap()], 0.0);
    assert_eq!(page.kpis, app.page("home", None).unwrap().kpis);
}
