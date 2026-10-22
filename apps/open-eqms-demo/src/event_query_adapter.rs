use std::collections::BTreeMap;

use open_eqms_event_engine::types::{AppendSequence, EventRecord, EventTypeRef};
use open_eqms_query_engine::{
    CancellationState, ConsistencyBoundary, ConsistencyBoundaryUnavailable,
    ConsistencyBoundaryUnavailableReason, ConsistencySlot, ExecutableQuerySourceProvider,
    QueryEngineError, QueryEngineResult, QueryRecord, QuerySchema, QuerySourceProvider,
    QuerySourceRef, SourceCapabilities, StableOrderingKey,
};
use open_eqms_runtime_contracts::{PropertyValue, PropertyValueKind};

use crate::scenario::DemoEventEngine;

/// Prefix reserved for Event metadata fields, kept distinct from payload fields.
pub const EVENT_META_PREFIX: &str = "meta.";

const META_EVENT_TYPE: &str = "meta.event_type";
const META_EVENT_TYPE_VERSION: &str = "meta.event_type_version";
const META_APPEND_SEQUENCE: &str = "meta.append_sequence";
const META_OCCURRED_AT: &str = "meta.occurred_at";
const META_RECORDED_AT: &str = "meta.recorded_at";
const META_SOURCE: &str = "meta.source";
const META_OBJECT_ID: &str = "meta.object_id";
const EVENT_PAGE_SIZE: usize = 100;

/// Read-only Query Engine source backed by the demo's Event Engine instance.
///
/// Reads only through Event Engine's public `read_sequence_range` and
/// `get_event_type` operations (SPEC-002); it never touches event storage.
pub struct EventEngineQuerySource {
    source: QuerySourceRef,
    event_types: Vec<EventTypeRef>,
    engine: DemoEventEngine,
}

impl EventEngineQuerySource {
    pub fn new(
        source: QuerySourceRef,
        event_types: Vec<EventTypeRef>,
        engine: DemoEventEngine,
    ) -> Self {
        Self {
            source,
            event_types,
            engine,
        }
    }

    fn source_unavailable(&self, message: impl Into<String>) -> QueryEngineError {
        QueryEngineError::SourceUnavailable {
            source: self.source.clone(),
            message: message.into(),
        }
    }

    fn declare_field(
        &self,
        fields: &mut BTreeMap<String, PropertyValueKind>,
        name: String,
        kind: PropertyValueKind,
    ) -> QueryEngineResult<()> {
        match fields.get(&name) {
            Some(existing) if *existing != kind => Err(self
                .source_unavailable(format!("conflicting kinds declared for query field {name}"))),
            Some(_) => Ok(()),
            None => {
                fields.insert(name, kind);
                Ok(())
            }
        }
    }
}

impl QuerySourceProvider for EventEngineQuerySource {
    fn source_ref(&self) -> &QuerySourceRef {
        &self.source
    }

    fn capabilities(&self) -> SourceCapabilities {
        SourceCapabilities {
            predicates: true,
            projection: true,
            sorting: true,
            ..SourceCapabilities::none()
        }
    }

    fn describe_schema(&self) -> QueryEngineResult<QuerySchema> {
        let mut fields = BTreeMap::new();
        for (name, kind) in [
            (META_EVENT_TYPE, PropertyValueKind::EnumValue),
            (META_EVENT_TYPE_VERSION, PropertyValueKind::Number),
            (META_APPEND_SEQUENCE, PropertyValueKind::Number),
            (META_OCCURRED_AT, PropertyValueKind::DateTime),
            (META_RECORDED_AT, PropertyValueKind::DateTime),
            (META_SOURCE, PropertyValueKind::Text),
            (META_OBJECT_ID, PropertyValueKind::Reference),
        ] {
            self.declare_field(&mut fields, name.to_owned(), kind)?;
        }
        for event_type in &self.event_types {
            let definition = self
                .engine
                .get_event_type(event_type)
                .map_err(|error| self.source_unavailable(error.to_string()))?;
            for (name, field) in definition.payload_fields {
                self.declare_field(&mut fields, name, field.kind)?;
            }
        }
        Ok(QuerySchema { fields })
    }
}

impl ExecutableQuerySourceProvider for EventEngineQuerySource {
    fn consistency_boundary(&self) -> QueryEngineResult<ConsistencyBoundary> {
        // Event Engine has no public "current maximum Append Sequence" API yet;
        // ADR-0005 point 9 scopes that to its own future SPEC amendment.
        Ok(ConsistencyBoundary::empty().with_event_engine(ConsistencySlot::Unavailable(
            ConsistencyBoundaryUnavailable::new(
                ConsistencyBoundaryUnavailableReason::ComponentApiNotAvailable,
                "event-engine has no public append-sequence upper-bound API yet (ADR-0005 point 9)",
            ),
        )))
    }

    fn read_records(
        &self,
        cancellation: &CancellationState,
    ) -> QueryEngineResult<Vec<QueryRecord>> {
        let mut records = Vec::new();
        let mut start = Some(AppendSequence::first());
        while let Some(current) = start {
            cancellation.check_cancelled()?;
            let range = self
                .engine
                .read_sequence_range(current, EVENT_PAGE_SIZE)
                .map_err(|error| self.source_unavailable(error.to_string()))?;
            for event in &range.events {
                if self.event_types.contains(&event.event_type) {
                    records.push(event_to_query_record(&self.source, event));
                }
            }
            start = range.next_start;
        }
        Ok(records)
    }
}

fn event_to_query_record(source: &QuerySourceRef, event: &EventRecord) -> QueryRecord {
    let mut fields = event.payload.clone();
    fields.insert(
        META_EVENT_TYPE.to_owned(),
        PropertyValue::EnumValue(event.event_type.name.clone()),
    );
    fields.insert(
        META_EVENT_TYPE_VERSION.to_owned(),
        PropertyValue::Number(f64::from(event.event_type.version)),
    );
    fields.insert(
        META_APPEND_SEQUENCE.to_owned(),
        PropertyValue::Number(event.append_sequence.value() as f64),
    );
    fields.insert(
        META_OCCURRED_AT.to_owned(),
        PropertyValue::DateTime(event.occurred_at.as_str().to_owned()),
    );
    fields.insert(
        META_RECORDED_AT.to_owned(),
        PropertyValue::DateTime(event.recorded_at.as_str().to_owned()),
    );
    // Only single-subject events expose meta.object_id; the query model has no
    // list-valued field, so events with zero or several references omit it.
    if let [only] = event.object_refs.iter().collect::<Vec<_>>()[..] {
        fields.insert(
            META_OBJECT_ID.to_owned(),
            PropertyValue::Reference(only.clone()),
        );
    }
    fields.insert(
        META_SOURCE.to_owned(),
        PropertyValue::Text {
            value: event.source.as_str().to_owned(),
            language: None,
        },
    );
    QueryRecord::source_fact(
        source.clone(),
        event.event_type.name.clone(),
        event.id.as_str().to_owned(),
        StableOrderingKey::new(vec![format!("{:020}", event.append_sequence.value())]),
        fields,
    )
    .with_timestamps(BTreeMap::from([
        (
            "occurred_at".to_owned(),
            event.occurred_at.as_str().to_owned(),
        ),
        (
            "recorded_at".to_owned(),
            event.recorded_at.as_str().to_owned(),
        ),
    ]))
}
