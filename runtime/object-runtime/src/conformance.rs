//! Storage-provider conformance suite for SPEC-001 (with Amendment 1, ADR-0002).
//!
//! Any Storage Provider must pass [`run_all`]. A provider that supports Unit-of-Work
//! participation must also pass [`run_unit_of_work`]. The cases drive the provider through
//! the public Object Runtime API, and also call the provider directly where the Runtime's
//! own checks would otherwise hide a provider that does not enforce its contract (duplicate
//! identities, expected versions).
//!
//! Compiled for this crate's own tests and, for other crates, behind the `conformance`
//! feature. It is test code: a failing check panics with the name of the case.
//!
//! Cases that need a provider-specific failure hook (forced storage failures) are not here;
//! each provider tests those itself.

use crate::errors::ObjectRuntimeError;
use crate::storage::{ObjectIdGenerator, StorageProvider};
use crate::types::{
    AttachmentSetRef, CommentThreadRef, ExternalReference, LifecycleState, ObjectId, ObjectRecord,
    ObjectTypeDefinition, ObjectTypeRef, OwnershipInfo, PermissionScopeRef, PropertyChange,
    PropertyDefinition, PropertyValue, PropertyValueKind, Relation, RelationCardinality,
    RelationDefinition, RetentionRuleRef, StructuralConstraints, Version,
};
use crate::{CreateObjectRequest, ObjectChanges, ObjectRuntime, UpdateObjectRequest};
use open_eqms_runtime_contracts::UnitOfWork;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Barrier};
use std::thread;

/// Names of the cases run by [`run_all`], in order.
pub const CASES: [&str; 9] = [
    "create_read_update_and_visit",
    "every_property_kind_and_field_round_trips",
    "type_definitions_are_stored_per_version",
    "provider_rejects_a_duplicate_insert",
    "provider_enforces_the_expected_version",
    "stale_update_is_a_conflict_and_changes_nothing",
    "missing_objects_and_types_are_distinct_errors",
    "concurrent_updates_allow_exactly_one",
    "same_calls_produce_the_same_state",
];

/// Names of the cases run by [`run_unit_of_work`], in order.
pub const UNIT_OF_WORK_CASES: [&str; 4] = [
    "staged_update_is_invisible_until_commit",
    "rollback_discards_the_staged_update",
    "commit_rejects_a_staged_update_that_became_stale",
    "unknown_unit_of_work_is_an_error",
];

/// Runs every core case against fresh providers made by `make`. Panics on the first
/// failure, naming the case.
pub fn run_all<S, F>(make: F)
where
    S: StorageProvider + Send + 'static,
    F: Fn() -> S,
{
    create_read_update_and_visit(make());
    every_property_kind_and_field_round_trips(make());
    type_definitions_are_stored_per_version(make());
    provider_rejects_a_duplicate_insert(make());
    provider_enforces_the_expected_version(make());
    stale_update_is_a_conflict_and_changes_nothing(make());
    missing_objects_and_types_are_distinct_errors(make());
    concurrent_updates_allow_exactly_one(make());
    same_calls_produce_the_same_state(make(), make());
}

/// Runs the Unit-of-Work cases. `make` returns a provider whose clones share one store:
/// one clone goes into the Runtime, the other coordinates the Unit of Work, as an
/// orchestrating caller does (ADR-0002 point 4).
pub fn run_unit_of_work<S, F>(make: F)
where
    S: StorageProvider + Clone + Send + 'static,
    F: Fn() -> S,
{
    staged_update_is_invisible_until_commit(make());
    rollback_discards_the_staged_update(make());
    commit_rejects_a_staged_update_that_became_stale(make());
    unknown_unit_of_work_is_an_error(make());
}

/// Object identities handed out in a fixed order, then `conformance-object-<n>`.
pub struct ScriptedObjectIds {
    ids: Vec<ObjectId>,
    index: usize,
}

impl ScriptedObjectIds {
    /// Creates a generator that returns `ids` first.
    pub fn new(ids: &[&str]) -> Self {
        Self {
            ids: ids.iter().map(|id| ObjectId::new(*id)).collect(),
            index: 0,
        }
    }
}

impl ObjectIdGenerator for ScriptedObjectIds {
    fn next_id(&mut self) -> ObjectId {
        let id = self
            .ids
            .get(self.index)
            .cloned()
            .unwrap_or_else(|| ObjectId::new(format!("conformance-object-{}", self.index + 1)));
        self.index += 1;
        id
    }
}

type Runtime<S> = ObjectRuntime<S, ScriptedObjectIds>;

fn runtime<S: StorageProvider>(storage: S, ids: &[&str]) -> Runtime<S> {
    let runtime = ObjectRuntime::new(storage, ScriptedObjectIds::new(ids));
    runtime
        .register_object_type(simple_type(1))
        .expect("conformance: registering the base object type");
    runtime
}

fn type_ref(version: u32) -> ObjectTypeRef {
    ObjectTypeRef::new("conformance.machine", version)
}

fn property(name: &str, kind: PropertyValueKind, required: bool) -> (String, PropertyDefinition) {
    (
        name.to_owned(),
        PropertyDefinition::new(name, kind, required, StructuralConstraints::default()),
    )
}

fn simple_type(version: u32) -> ObjectTypeDefinition {
    ObjectTypeDefinition::new(
        type_ref(version),
        BTreeMap::from([
            property("name", PropertyValueKind::Text, true),
            property("count", PropertyValueKind::Number, false),
        ]),
        BTreeMap::from([(
            "parent".to_owned(),
            RelationDefinition::new("parent", RelationCardinality::new(0, Some(1))),
        )]),
        None,
    )
}

fn text(value: &str) -> PropertyValue {
    PropertyValue::Text {
        value: value.to_owned(),
        language: Some("en".to_owned()),
    }
}

fn request(name: &str) -> CreateObjectRequest {
    CreateObjectRequest {
        object_type: type_ref(1),
        properties: BTreeMap::from([("name".to_owned(), text(name))]),
        relations: BTreeSet::new(),
        lifecycle_state: LifecycleState::new("draft"),
        ownership: OwnershipInfo::new(ObjectId::new("owner-1"), BTreeSet::new()),
        permission_scope: PermissionScopeRef::new("scope-1"),
        retention_rule: None,
        external_references: BTreeSet::new(),
        comments_ref: None,
        attachments_ref: None,
    }
}

fn rename(object_id: &ObjectId, base_version: Version, name: &str) -> UpdateObjectRequest {
    let mut changes = ObjectChanges::default();
    changes
        .property_changes
        .insert("name".to_owned(), PropertyChange::Set(text(name)));
    UpdateObjectRequest {
        object_id: object_id.clone(),
        base_version,
        changes,
    }
}

fn all_objects<S: StorageProvider>(runtime: &Runtime<S>) -> Vec<ObjectRecord> {
    let mut records = Vec::new();
    runtime
        .visit_all_objects(|record| {
            records.push(record.clone());
            Ok(())
        })
        .expect("conformance: visiting all objects");
    records
}

fn sorted(mut records: Vec<ObjectRecord>) -> Vec<ObjectRecord> {
    records.sort_by(|left, right| left.id.cmp(&right.id));
    records
}

fn create_read_update_and_visit<S: StorageProvider>(storage: S) {
    let case = "create_read_update_and_visit";
    let runtime = runtime(storage, &["o-1", "o-2"]);
    let parent = runtime.create_object(request("Press")).expect(case);
    let mut child_request = request("Die");
    child_request
        .relations
        .insert(Relation::new("parent", parent.object_id.clone()));
    let child = runtime.create_object(child_request).expect(case);

    assert_eq!(parent.version, Version::initial(), "{case}");
    assert_eq!(
        runtime.read_object(&parent.object_id).expect(case),
        parent.record,
        "{case}"
    );
    assert_eq!(
        runtime.read_object(&child.object_id).expect(case),
        child.record,
        "{case}"
    );

    let updated = runtime
        .update_object(rename(&parent.object_id, parent.version, "Press 2"))
        .expect(case);
    assert_eq!(updated.version, Version::new(2), "{case}");
    assert_eq!(
        runtime.read_object(&parent.object_id).expect(case),
        updated,
        "{case}"
    );

    let visited = all_objects(&runtime);
    assert_eq!(
        sorted(visited.clone()),
        vec![updated, child.record],
        "{case}: every object visited once, in its current state"
    );
    assert_eq!(
        all_objects(&runtime),
        visited,
        "{case}: visits are repeatable"
    );
}

fn every_property_kind_and_field_round_trips<S: StorageProvider>(storage: S) {
    let case = "every_property_kind_and_field_round_trips";
    let runtime = runtime(storage, &["o-1", "o-2", "o-3"]);
    let all_kinds = ObjectTypeRef::new("conformance.all-kinds", 1);
    runtime
        .register_object_type(ObjectTypeDefinition::new(
            all_kinds.clone(),
            BTreeMap::from([
                property("text", PropertyValueKind::Text, false),
                property("text-empty", PropertyValueKind::Text, false),
                property("key", PropertyValueKind::LocalizedTextKey, false),
                property("number", PropertyValueKind::Number, false),
                property("number-negative", PropertyValueKind::Number, false),
                property("boolean", PropertyValueKind::Boolean, false),
                property("date", PropertyValueKind::DateTime, false),
                property("enum", PropertyValueKind::EnumValue, false),
                property("reference", PropertyValueKind::Reference, false),
                property("attachment", PropertyValueKind::AttachmentReference, false),
                property("blob", PropertyValueKind::BinaryBlob, false),
            ]),
            BTreeMap::from([(
                "uses".to_owned(),
                RelationDefinition::new("uses", RelationCardinality::new(0, None)),
            )]),
            Some("conformance-marker".to_owned()),
        ))
        .expect(case);
    let target = runtime.create_object(request("Target")).expect(case);

    let full = CreateObjectRequest {
        object_type: all_kinds.clone(),
        properties: BTreeMap::from([
            (
                "text".to_owned(),
                PropertyValue::Text {
                    value: "Prüfmerkmal — ščž 特性".to_owned(),
                    language: Some("de".to_owned()),
                },
            ),
            (
                "text-empty".to_owned(),
                PropertyValue::Text {
                    value: String::new(),
                    language: None,
                },
            ),
            (
                "key".to_owned(),
                PropertyValue::LocalizedTextKey("msg.machine".to_owned()),
            ),
            ("number".to_owned(), PropertyValue::Number(0.1 + 0.2)),
            (
                "number-negative".to_owned(),
                PropertyValue::Number(-2.5e-300),
            ),
            ("boolean".to_owned(), PropertyValue::Boolean(true)),
            (
                "date".to_owned(),
                PropertyValue::DateTime("2026-07-15T10:00:00Z".to_owned()),
            ),
            (
                "enum".to_owned(),
                PropertyValue::EnumValue("active".to_owned()),
            ),
            (
                "reference".to_owned(),
                PropertyValue::Reference(target.object_id.clone()),
            ),
            (
                "attachment".to_owned(),
                PropertyValue::AttachmentReference("att-1".to_owned()),
            ),
            (
                "blob".to_owned(),
                PropertyValue::BinaryBlob(vec![0, 255, 7, 0]),
            ),
        ]),
        relations: BTreeSet::from([Relation::new("uses", target.object_id.clone())]),
        lifecycle_state: LifecycleState::new("released"),
        ownership: OwnershipInfo::new(
            ObjectId::new("owner-2"),
            BTreeSet::from([ObjectId::new("user-b"), ObjectId::new("user-a")]),
        ),
        permission_scope: PermissionScopeRef::new("scope-2"),
        retention_rule: Some(RetentionRuleRef::new("retain-10y")),
        external_references: BTreeSet::from([
            ExternalReference::new("erp", "4711"),
            ExternalReference::new("cad", "A-100"),
        ]),
        comments_ref: Some(CommentThreadRef::new("comments-1")),
        attachments_ref: Some(AttachmentSetRef::new("attachments-1")),
    };
    let with_everything = runtime.create_object(full).expect(case);
    let mut minimal_request = request("Minimal");
    minimal_request.object_type = all_kinds.clone();
    minimal_request.properties.clear();
    let minimal = runtime.create_object(minimal_request).expect(case);

    assert_eq!(
        runtime.read_object(&with_everything.object_id).expect(case),
        with_everything.record,
        "{case}: every kind and every optional field set"
    );
    assert_eq!(
        runtime.read_object(&minimal.object_id).expect(case),
        minimal.record,
        "{case}: no properties and no optional fields"
    );
    assert_eq!(
        runtime
            .get_object_type(&all_kinds)
            .expect(case)
            .migration_marker,
        Some("conformance-marker".to_owned()),
        "{case}: type metadata"
    );
}

fn type_definitions_are_stored_per_version<S: StorageProvider>(storage: S) {
    let case = "type_definitions_are_stored_per_version";
    let runtime = runtime(storage, &[]);
    let mut v2 = simple_type(2);
    v2.properties
        .extend([property("serial", PropertyValueKind::Text, false)]);
    runtime.register_object_type(v2.clone()).expect(case);

    assert_eq!(
        runtime.get_object_type(&type_ref(1)).expect(case),
        simple_type(1),
        "{case}"
    );
    assert_eq!(
        runtime.get_object_type(&type_ref(2)).expect(case),
        v2,
        "{case}"
    );

    // An update of an existing version is stored and replaces the earlier definition.
    let mut v1_updated = simple_type(1);
    v1_updated
        .properties
        .extend([property("note", PropertyValueKind::Text, false)]);
    runtime
        .register_object_type(v1_updated.clone())
        .expect(case);
    assert_eq!(
        runtime.get_object_type(&type_ref(1)).expect(case),
        v1_updated,
        "{case}: registering again replaces that version"
    );
    assert_eq!(
        runtime.get_object_type(&type_ref(2)).expect(case),
        v2,
        "{case}"
    );
}

fn provider_rejects_a_duplicate_insert<S: StorageProvider>(mut storage: S) {
    let case = "provider_rejects_a_duplicate_insert";
    let first = record("o-1", "First", Version::initial());

    storage.insert_object(first.clone()).expect(case);
    assert!(
        matches!(
            storage.insert_object(record("o-1", "Second", Version::initial())),
            Err(ObjectRuntimeError::DuplicateIdentity { .. })
        ),
        "{case}"
    );
    assert_eq!(
        storage.get_object(&first.id).expect(case),
        Some(first),
        "{case}"
    );
    assert!(
        storage.object_exists(&ObjectId::new("o-1")).expect(case),
        "{case}"
    );
    assert!(
        !storage.object_exists(&ObjectId::new("o-9")).expect(case),
        "{case}"
    );
}

fn provider_enforces_the_expected_version<S: StorageProvider>(mut storage: S) {
    let case = "provider_enforces_the_expected_version";
    storage
        .insert_object(record("o-1", "First", Version::initial()))
        .expect(case);

    assert!(
        matches!(
            storage.replace_object(record("o-1", "Wrong", Version::new(3)), Version::new(2)),
            Err(ObjectRuntimeError::VersionConflict { .. })
        ),
        "{case}: wrong expected version"
    );
    assert!(
        matches!(
            storage.replace_object(
                record("o-9", "Missing", Version::new(2)),
                Version::initial()
            ),
            Err(ObjectRuntimeError::ObjectNotFound { .. })
        ),
        "{case}: missing object"
    );
    let second = record("o-1", "Second", Version::new(2));
    storage
        .replace_object(second.clone(), Version::initial())
        .expect(case);
    assert_eq!(
        storage.get_object(&second.id).expect(case),
        Some(second),
        "{case}: the right expected version replaces the record"
    );
}

/// A minimal valid record for the direct provider cases.
fn record(id: &str, name: &str, version: Version) -> ObjectRecord {
    ObjectRecord::new(
        ObjectId::new(id),
        type_ref(1),
        BTreeMap::from([("name".to_owned(), text(name))]),
        BTreeSet::new(),
        LifecycleState::new("draft"),
        OwnershipInfo::new(ObjectId::new("owner-1"), BTreeSet::new()),
        PermissionScopeRef::new("scope-1"),
        version,
        None,
        BTreeSet::new(),
        None,
        None,
    )
}

fn stale_update_is_a_conflict_and_changes_nothing<S: StorageProvider>(storage: S) {
    let case = "stale_update_is_a_conflict_and_changes_nothing";
    let runtime = runtime(storage, &["o-1"]);
    let created = runtime.create_object(request("Press")).expect(case);
    let updated = runtime
        .update_object(rename(&created.object_id, created.version, "Press 2"))
        .expect(case);

    assert!(
        matches!(
            runtime.update_object(rename(&created.object_id, created.version, "Stale")),
            Err(ObjectRuntimeError::VersionConflict { .. })
        ),
        "{case}"
    );
    assert_eq!(
        runtime.read_object(&created.object_id).expect(case),
        updated,
        "{case}"
    );
}

fn missing_objects_and_types_are_distinct_errors<S: StorageProvider>(storage: S) {
    let case = "missing_objects_and_types_are_distinct_errors";
    let runtime = runtime(storage, &[]);

    assert!(
        matches!(
            runtime.read_object(&ObjectId::new("missing")),
            Err(ObjectRuntimeError::ObjectNotFound { .. })
        ),
        "{case}"
    );
    assert!(
        matches!(
            runtime.get_object_type(&type_ref(99)),
            Err(ObjectRuntimeError::ObjectTypeNotFound { .. })
        ),
        "{case}"
    );
    assert!(all_objects(&runtime).is_empty(), "{case}: nothing stored");
}

fn concurrent_updates_allow_exactly_one<S>(storage: S)
where
    S: StorageProvider + Send + 'static,
{
    let case = "concurrent_updates_allow_exactly_one";
    let runtime = runtime(storage, &["o-1"]);
    let created = runtime.create_object(request("Press")).expect(case);
    let barrier = Arc::new(Barrier::new(2));
    let handles = ["First", "Second"].map(|name| {
        let runtime = runtime.clone();
        let barrier = Arc::clone(&barrier);
        let request = rename(&created.object_id, created.version, name);
        thread::spawn(move || {
            barrier.wait();
            runtime.update_object(request)
        })
    });
    let results = handles.map(|handle| handle.join().expect(case));

    assert_eq!(
        results.iter().filter(|result| result.is_ok()).count(),
        1,
        "{case}"
    );
    assert_eq!(
        results
            .iter()
            .filter(|result| matches!(result, Err(ObjectRuntimeError::VersionConflict { .. })))
            .count(),
        1,
        "{case}"
    );
    assert_eq!(
        runtime.read_object(&created.object_id).expect(case).version,
        Version::new(2),
        "{case}"
    );
}

fn same_calls_produce_the_same_state<S: StorageProvider>(first: S, second: S) {
    let case = "same_calls_produce_the_same_state";
    let run = |storage: S| {
        let runtime = runtime(storage, &[]);
        let created = runtime.create_object(request("Press")).expect(case);
        runtime.create_object(request("Die")).expect(case);
        runtime
            .update_object(rename(&created.object_id, created.version, "Press 2"))
            .expect(case);
        sorted(all_objects(&runtime))
    };

    assert_eq!(run(first), run(second), "{case}");
}

fn staged_update_is_invisible_until_commit<S: StorageProvider + Clone>(storage: S) {
    let case = "staged_update_is_invisible_until_commit";
    let mut coordinator = storage.clone();
    let runtime = runtime(storage, &["o-1"]);
    let created = runtime.create_object(request("Press")).expect(case);
    let unit = UnitOfWork::new("conformance-uow-commit");
    coordinator.begin_unit_of_work(&unit).expect(case);

    let staged = runtime
        .update_object_in_unit_of_work(rename(&created.object_id, created.version, "Staged"), &unit)
        .expect(case);
    assert_eq!(
        runtime.read_object(&created.object_id).expect(case),
        created.record,
        "{case}: not visible before commit"
    );

    coordinator.commit_unit_of_work(&unit).expect(case);
    assert_eq!(
        runtime.read_object(&created.object_id).expect(case),
        staged,
        "{case}: visible after commit"
    );
}

fn rollback_discards_the_staged_update<S: StorageProvider + Clone>(storage: S) {
    let case = "rollback_discards_the_staged_update";
    let mut coordinator = storage.clone();
    let runtime = runtime(storage, &["o-1"]);
    let created = runtime.create_object(request("Press")).expect(case);
    let unit = UnitOfWork::new("conformance-uow-rollback");
    coordinator.begin_unit_of_work(&unit).expect(case);
    runtime
        .update_object_in_unit_of_work(rename(&created.object_id, created.version, "Staged"), &unit)
        .expect(case);

    coordinator.rollback_unit_of_work(&unit).expect(case);
    assert_eq!(
        runtime.read_object(&created.object_id).expect(case),
        created.record,
        "{case}"
    );
}

fn commit_rejects_a_staged_update_that_became_stale<S: StorageProvider + Clone>(storage: S) {
    let case = "commit_rejects_a_staged_update_that_became_stale";
    let mut coordinator = storage.clone();
    let runtime = runtime(storage, &["o-1"]);
    let created = runtime.create_object(request("Press")).expect(case);
    let unit = UnitOfWork::new("conformance-uow-stale");
    coordinator.begin_unit_of_work(&unit).expect(case);
    runtime
        .update_object_in_unit_of_work(rename(&created.object_id, created.version, "Staged"), &unit)
        .expect(case);
    let independent = runtime
        .update_object(rename(&created.object_id, created.version, "Independent"))
        .expect(case);

    assert!(
        coordinator.commit_unit_of_work(&unit).is_err(),
        "{case}: the staged write was based on an older version"
    );
    assert_eq!(
        runtime.read_object(&created.object_id).expect(case),
        independent,
        "{case}: the independent update stands"
    );
}

fn unknown_unit_of_work_is_an_error<S: StorageProvider + Clone>(storage: S) {
    let case = "unknown_unit_of_work_is_an_error";
    let mut coordinator = storage.clone();
    let runtime = runtime(storage, &["o-1"]);
    let created = runtime.create_object(request("Press")).expect(case);
    let unknown = UnitOfWork::new("conformance-uow-never-begun");

    assert!(
        coordinator.commit_unit_of_work(&unknown).is_err(),
        "{case}: commit"
    );
    assert!(
        coordinator.rollback_unit_of_work(&unknown).is_err(),
        "{case}: rollback"
    );
    assert!(
        runtime
            .update_object_in_unit_of_work(
                rename(&created.object_id, created.version, "Staged"),
                &unknown
            )
            .is_err(),
        "{case}: staging"
    );
    assert_eq!(
        runtime.read_object(&created.object_id).expect(case),
        created.record,
        "{case}"
    );
}
