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

const EVENT_TYPE_FIELD: &str = "event_type";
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
        self.declare_field(
            &mut fields,
            EVENT_TYPE_FIELD.to_owned(),
            PropertyValueKind::EnumValue,
        )?;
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
        EVENT_TYPE_FIELD.to_owned(),
        PropertyValue::EnumValue(event.event_type.name.clone()),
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
