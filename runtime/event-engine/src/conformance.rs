//! Storage-provider conformance suite for SPEC-002.
//!
//! SPEC-002 "Testing Requirements" asks for a conformance suite that runs against any
//! Storage Provider implementation without modification. This module is that suite. It
//! drives a provider only through the public Event Engine API, so a provider passes when
//! the engine behaves as SPEC-002 requires on top of it.
//!
//! Compiled for this crate's own tests and, for other crates, behind the `conformance`
//! feature. It is test code: a failing check panics with the name of the case.
//!
//! Cases that need a provider-specific failure hook (a forced storage failure during
//! append) are not here; each provider tests those itself.

use crate::errors::EventEngineError;
use crate::storage::{AppendSequenceGenerator, EventIdGenerator, StorageProvider};
use crate::types::{
    AppendSequence, CausationId, CorrelationId, EventId, EventSource, EventTimestamp,
    EventTypeDefinition, EventTypeRef, ObjectId, PayloadConstraints, PayloadFieldDefinition,
    PropertyValue, PropertyValueKind,
};
use crate::{AppendEventRequest, EventEngine};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Barrier};
use std::thread;

/// Names of the cases run by [`run_all`], in order.
pub const CASES: [&str; 10] = [
    "append_then_read_by_identity_and_range",
    "range_reads_continue_incrementally",
    "every_payload_kind_round_trips_exactly",
    "duplicate_identity_is_rejected_and_log_unchanged",
    "duplicate_append_sequence_is_rejected_and_log_unchanged",
    "event_type_versions_are_append_only",
    "missing_records_are_distinct_errors",
    "reads_are_repeatable_and_ordered",
    "concurrent_appends_receive_distinct_sequences",
    "same_calls_produce_the_same_log",
];

/// Runs every case against fresh providers made by `make`. Panics on the first failure,
/// naming the case.
pub fn run_all<S, F>(make: F)
where
    S: StorageProvider + Send + 'static,
    F: Fn() -> S,
{
    append_then_read_by_identity_and_range(make());
    range_reads_continue_incrementally(make());
    every_payload_kind_round_trips_exactly(make());
    duplicate_identity_is_rejected_and_log_unchanged(make());
    duplicate_append_sequence_is_rejected_and_log_unchanged(make());
    event_type_versions_are_append_only(make());
    missing_records_are_distinct_errors(make());
    reads_are_repeatable_and_ordered(make());
    concurrent_appends_receive_distinct_sequences(make());
    same_calls_produce_the_same_log(make(), make());
}

/// Event identities handed out in a fixed order, then `conformance-event-<n>`.
pub struct ScriptedEventIds {
    ids: Vec<EventId>,
    index: usize,
}

impl ScriptedEventIds {
    /// Creates a generator that returns `ids` first.
    pub fn new(ids: &[&str]) -> Self {
        Self {
            ids: ids.iter().map(|id| EventId::new(*id)).collect(),
            index: 0,
        }
    }
}

impl EventIdGenerator for ScriptedEventIds {
    fn next_id(&mut self) -> EventId {
        let id = self
            .ids
            .get(self.index)
            .cloned()
            .unwrap_or_else(|| EventId::new(format!("conformance-event-{}", self.index + 1)));
        self.index += 1;
        id
    }
}

/// Append sequences handed out in a fixed order, then counting on from the last one.
pub struct ScriptedSequences {
    sequences: Vec<u64>,
    index: usize,
}

impl ScriptedSequences {
    /// Creates a generator that returns `sequences` first.
    pub fn new(sequences: &[u64]) -> Self {
        Self {
            sequences: sequences.to_vec(),
            index: 0,
        }
    }
}

impl AppendSequenceGenerator for ScriptedSequences {
    fn next_sequence(&mut self) -> AppendSequence {
        let value = self
            .sequences
            .get(self.index)
            .copied()
            .unwrap_or(self.index as u64 + 1);
        self.index += 1;
        AppendSequence::new(value)
    }
}

type Engine<S> = EventEngine<S, ScriptedEventIds, ScriptedSequences>;

fn engine<S: StorageProvider>(storage: S, ids: &[&str], sequences: &[u64]) -> Engine<S> {
    let engine = EventEngine::new(
        storage,
        ScriptedEventIds::new(ids),
        ScriptedSequences::new(sequences),
    );
    engine
        .register_event_type(simple_type(1))
        .expect("conformance: registering the base event type");
    engine
}

fn type_ref(version: u32) -> EventTypeRef {
    EventTypeRef::new("conformance.machine-stopped", version)
}

fn field(name: &str, kind: PropertyValueKind, required: bool) -> (String, PayloadFieldDefinition) {
    (
        name.to_owned(),
        PayloadFieldDefinition::new(name, kind, required, PayloadConstraints::default()),
    )
}

fn simple_type(version: u32) -> EventTypeDefinition {
    EventTypeDefinition::new(
        type_ref(version),
        BTreeMap::from([
            field("machine", PropertyValueKind::Reference, true),
            field("note", PropertyValueKind::Text, false),
        ]),
    )
}

fn request(machine: &str) -> AppendEventRequest {
    AppendEventRequest {
        event_type: type_ref(1),
        payload: BTreeMap::from([(
            "machine".to_owned(),
            PropertyValue::Reference(ObjectId::new(machine)),
        )]),
        occurred_at: EventTimestamp::new("2026-07-15T10:00:00Z"),
        recorded_at: EventTimestamp::new("2026-07-15T10:00:01Z"),
        source: EventSource::new("conformance-source"),
        object_refs: BTreeSet::from([ObjectId::new(machine)]),
        correlation_id: None,
        causation_id: None,
    }
}

fn whole_log<S: StorageProvider>(engine: &Engine<S>) -> Vec<crate::types::EventRecord> {
    engine
        .read_sequence_range(AppendSequence::first(), 10_000)
        .expect("conformance: reading the whole log")
        .events
}

fn append_then_read_by_identity_and_range<S: StorageProvider>(storage: S) {
    let case = "append_then_read_by_identity_and_range";
    let engine = engine(storage, &["e-1", "e-2"], &[1, 2]);
    let first = engine.append_event(request("m-1")).expect(case);
    let second = engine.append_event(request("m-2")).expect(case);

    assert_eq!(first.event_id, EventId::new("e-1"), "{case}");
    assert_eq!(
        engine.read_event(&first.event_id).expect(case),
        first.record,
        "{case}"
    );
    assert_eq!(
        engine.read_event(&second.event_id).expect(case),
        second.record,
        "{case}"
    );
    let range = engine
        .read_sequence_range(AppendSequence::first(), 10)
        .expect(case);
    assert_eq!(range.events, vec![first.record, second.record], "{case}");
    assert_eq!(range.next_start, Some(AppendSequence::new(3)), "{case}");
}

fn range_reads_continue_incrementally<S: StorageProvider>(storage: S) {
    let case = "range_reads_continue_incrementally";
    let engine = engine(storage, &[], &[]);
    for machine in ["m-1", "m-2", "m-3"] {
        engine.append_event(request(machine)).expect(case);
    }

    let first = engine
        .read_sequence_range(AppendSequence::first(), 2)
        .expect(case);
    assert_eq!(first.events.len(), 2, "{case}: first batch");
    let next = first.next_start.expect(case);
    let second = engine.read_sequence_range(next, 2).expect(case);
    assert_eq!(second.events.len(), 1, "{case}: second batch");
    assert_eq!(
        second.events[0].append_sequence,
        AppendSequence::new(3),
        "{case}: ascending order"
    );
    let past_end = engine
        .read_sequence_range(second.next_start.expect(case), 2)
        .expect(case);
    assert!(past_end.events.is_empty(), "{case}: nothing past the end");
    assert_eq!(past_end.next_start, None, "{case}");
}

fn every_payload_kind_round_trips_exactly<S: StorageProvider>(storage: S) {
    let case = "every_payload_kind_round_trips_exactly";
    let engine = engine(storage, &["e-1", "e-2"], &[1, 2]);
    let all_kinds = type_ref(7);
    engine
        .register_event_type(EventTypeDefinition::new(
            all_kinds.clone(),
            BTreeMap::from([
                field("text", PropertyValueKind::Text, true),
                field("text-untagged", PropertyValueKind::Text, true),
                field("text-empty", PropertyValueKind::Text, true),
                field("key", PropertyValueKind::LocalizedTextKey, true),
                field("number", PropertyValueKind::Number, true),
                field("number-negative", PropertyValueKind::Number, true),
                field("number-tiny", PropertyValueKind::Number, true),
                field("boolean", PropertyValueKind::Boolean, true),
                field("date", PropertyValueKind::DateTime, true),
                field("enum", PropertyValueKind::EnumValue, true),
                field("reference", PropertyValueKind::Reference, true),
                field("attachment", PropertyValueKind::AttachmentReference, true),
                field("blob", PropertyValueKind::BinaryBlob, true),
                field("absent", PropertyValueKind::Text, false),
            ]),
        ))
        .expect(case);
    let payload = BTreeMap::from([
        (
            "text".to_owned(),
            PropertyValue::Text {
                value: "Temperatur über Grenzwert — ščž 温度".to_owned(),
                language: Some("de".to_owned()),
            },
        ),
        (
            "text-untagged".to_owned(),
            PropertyValue::Text {
                value: "plain".to_owned(),
                language: None,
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
            PropertyValue::LocalizedTextKey("msg.machine.stopped".to_owned()),
        ),
        ("number".to_owned(), PropertyValue::Number(0.1 + 0.2)),
        (
            "number-negative".to_owned(),
            PropertyValue::Number(-1.5e300),
        ),
        (
            "number-tiny".to_owned(),
            PropertyValue::Number(f64::MIN_POSITIVE),
        ),
        ("boolean".to_owned(), PropertyValue::Boolean(false)),
        (
            "date".to_owned(),
            PropertyValue::DateTime("2026-07-15T10:00:00+02:00".to_owned()),
        ),
        (
            "enum".to_owned(),
            PropertyValue::EnumValue("stopped".to_owned()),
        ),
        (
            "reference".to_owned(),
            PropertyValue::Reference(ObjectId::new("m-1")),
        ),
        (
            "attachment".to_owned(),
            PropertyValue::AttachmentReference("att-0001".to_owned()),
        ),
        (
            "blob".to_owned(),
            PropertyValue::BinaryBlob(vec![0, 1, 254, 255, 0]),
        ),
    ]);
    let mut full = request("m-1");
    full.event_type = all_kinds;
    full.payload = payload;
    full.object_refs = BTreeSet::from([ObjectId::new("m-1"), ObjectId::new("m-2")]);
    full.correlation_id = Some(CorrelationId::new("corr-1"));
    full.causation_id = Some(CausationId::new("cause-1"));
    let with_everything = engine.append_event(full).expect(case);
    let minimal = engine.append_event(request("m-3")).expect(case);

    assert_eq!(
        engine.read_event(&with_everything.event_id).expect(case),
        with_everything.record,
        "{case}: every kind, both optional references"
    );
    assert_eq!(
        engine.read_event(&minimal.event_id).expect(case),
        minimal.record,
        "{case}: no optional references"
    );
    assert_eq!(
        whole_log(&engine),
        vec![with_everything.record, minimal.record],
        "{case}: range read"
    );
}

fn duplicate_identity_is_rejected_and_log_unchanged<S: StorageProvider>(storage: S) {
    let case = "duplicate_identity_is_rejected_and_log_unchanged";
    let engine = engine(storage, &["same", "same"], &[1, 2]);
    let first = engine.append_event(request("m-1")).expect(case);

    assert!(
        matches!(
            engine.append_event(request("m-2")),
            Err(EventEngineError::DuplicateIdentity { .. })
        ),
        "{case}"
    );
    assert_eq!(whole_log(&engine), vec![first.record], "{case}");
}

fn duplicate_append_sequence_is_rejected_and_log_unchanged<S: StorageProvider>(storage: S) {
    let case = "duplicate_append_sequence_is_rejected_and_log_unchanged";
    let engine = engine(storage, &["e-1", "e-2"], &[1, 1]);
    let first = engine.append_event(request("m-1")).expect(case);

    assert!(
        matches!(
            engine.append_event(request("m-2")),
            Err(EventEngineError::AppendSequenceConflict { .. })
        ),
        "{case}"
    );
    assert!(
        matches!(
            engine.read_event(&EventId::new("e-2")),
            Err(EventEngineError::EventNotFound { .. })
        ),
        "{case}: the rejected event is not stored"
    );
    assert_eq!(whole_log(&engine), vec![first.record], "{case}");
}

fn event_type_versions_are_append_only<S: StorageProvider>(storage: S) {
    let case = "event_type_versions_are_append_only";
    let engine = engine(storage, &["e-1"], &[1]);
    let first = engine.append_event(request("m-1")).expect(case);

    let mut changed_v1 = simple_type(1);
    changed_v1
        .payload_fields
        .extend([field("extra", PropertyValueKind::Boolean, false)]);
    assert!(
        matches!(
            engine.register_event_type(changed_v1),
            Err(EventEngineError::MalformedMetadata { .. })
        ),
        "{case}: an existing version cannot be redefined"
    );
    let mut v2 = simple_type(2);
    v2.payload_fields
        .extend([field("extra", PropertyValueKind::Boolean, false)]);
    engine.register_event_type(v2.clone()).expect(case);

    assert_eq!(
        engine.get_event_type(&type_ref(1)).expect(case),
        simple_type(1),
        "{case}"
    );
    assert_eq!(
        engine.get_event_type(&type_ref(2)).expect(case),
        v2,
        "{case}"
    );
    assert_eq!(
        engine.read_event(&first.event_id).expect(case),
        first.record,
        "{case}"
    );
}

fn missing_records_are_distinct_errors<S: StorageProvider>(storage: S) {
    let case = "missing_records_are_distinct_errors";
    let engine = engine(storage, &[], &[]);

    assert!(
        matches!(
            engine.read_event(&EventId::new("missing")),
            Err(EventEngineError::EventNotFound { .. })
        ),
        "{case}"
    );
    assert!(
        matches!(
            engine.get_event_type(&type_ref(99)),
            Err(EventEngineError::EventTypeNotFound { .. })
        ),
        "{case}"
    );
    let range = engine
        .read_sequence_range(AppendSequence::first(), 10)
        .expect(case);
    assert!(
        range.events.is_empty() && range.next_start.is_none(),
        "{case}"
    );
}

fn reads_are_repeatable_and_ordered<S: StorageProvider>(storage: S) {
    let case = "reads_are_repeatable_and_ordered";
    let engine = engine(storage, &["e-1"], &[1]);
    let mut with_note = request("m-1");
    with_note.payload.insert(
        "note".to_owned(),
        PropertyValue::Text {
            value: "first".to_owned(),
            language: Some("en".to_owned()),
        },
    );
    let appended = engine.append_event(with_note).expect(case);

    let once = engine.read_event(&appended.event_id).expect(case);
    let twice = engine.read_event(&appended.event_id).expect(case);
    assert_eq!(once, twice, "{case}");
    assert_eq!(
        once.payload.keys().collect::<Vec<_>>(),
        vec!["machine", "note"],
        "{case}: payload fields in name order"
    );
}

fn concurrent_appends_receive_distinct_sequences<S>(storage: S)
where
    S: StorageProvider + Send + 'static,
{
    let case = "concurrent_appends_receive_distinct_sequences";
    let engine = engine(storage, &["e-1", "e-2"], &[1, 2]);
    let barrier = Arc::new(Barrier::new(2));
    let handles = ["m-1", "m-2"].map(|machine| {
        let engine = engine.clone();
        let barrier = Arc::clone(&barrier);
        thread::spawn(move || {
            barrier.wait();
            engine.append_event(request(machine))
        })
    });
    let mut sequences = handles
        .map(|handle| handle.join().expect(case).expect(case).append_sequence)
        .to_vec();
    sequences.sort();

    assert_eq!(
        sequences,
        vec![AppendSequence::new(1), AppendSequence::new(2)],
        "{case}"
    );
    assert_eq!(whole_log(&engine).len(), 2, "{case}");
}

fn same_calls_produce_the_same_log<S: StorageProvider>(first: S, second: S) {
    let case = "same_calls_produce_the_same_log";
    let run = |storage: S| {
        let engine = engine(storage, &[], &[]);
        for machine in ["m-1", "m-2", "m-3"] {
            engine.append_event(request(machine)).expect(case);
        }
        whole_log(&engine)
    };

    assert_eq!(run(first), run(second), "{case}");
}
