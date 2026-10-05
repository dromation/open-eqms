use open_eqms_object_runtime::types::{ObjectRecord, ObjectTypeRef};
use open_eqms_query_engine::{
    CancellationState, ConsistencyBoundary, ConsistencyBoundaryUnavailable,
    ConsistencyBoundaryUnavailableReason, ConsistencySlot, ExecutableQuerySourceProvider,
    QueryEngineError, QueryEngineResult, QueryRecord, QuerySchema, QuerySourceProvider,
    QuerySourceRef, SourceCapabilities, StableOrderingKey,
};

use crate::scenario::DemoObjectRuntime;

/// Read-only Query Engine source backed by the demo's Object Runtime instance.
///
/// This is the demo's first real engine adapter: it reads through Object
/// Runtime's existing public `visit_all_objects` bulk-read surface (SPEC-001
/// Section 6) and never writes or bypasses Object Runtime's own API.
pub struct ObjectRuntimeQuerySource {
    source: QuerySourceRef,
    object_type: ObjectTypeRef,
    runtime: DemoObjectRuntime,
}

impl ObjectRuntimeQuerySource {
    pub fn new(
        source: QuerySourceRef,
        object_type: ObjectTypeRef,
        runtime: DemoObjectRuntime,
    ) -> Self {
        Self {
            source,
            object_type,
            runtime,
        }
    }

    fn source_unavailable(&self, message: impl Into<String>) -> QueryEngineError {
        QueryEngineError::SourceUnavailable {
            source: self.source.clone(),
            message: message.into(),
        }
    }
}

impl QuerySourceProvider for ObjectRuntimeQuerySource {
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
        let definition = self
            .runtime
            .get_object_type(&self.object_type)
            .map_err(|error| self.source_unavailable(error.to_string()))?;
        Ok(QuerySchema {
            fields: definition
                .properties
                .into_iter()
                .map(|(name, property)| (name, property.kind))
                .collect(),
        })
    }
}

impl ExecutableQuerySourceProvider for ObjectRuntimeQuerySource {
    fn consistency_boundary(&self) -> QueryEngineResult<ConsistencyBoundary> {
        // Object Runtime does not yet expose a public revision/snapshot marker
        // API. ADR-0005 point 9 explicitly flags this as its own, separately
        // gated future SPEC amendment, so this adapter reports the slot as
        // unavailable rather than inventing a marker here.
        Ok(ConsistencyBoundary::empty().with_object_runtime(ConsistencySlot::Unavailable(
            ConsistencyBoundaryUnavailable::new(
                ConsistencyBoundaryUnavailableReason::ComponentApiNotAvailable,
                "object-runtime has no public revision/snapshot marker API yet (ADR-0005 point 9)",
            ),
        )))
    }

    fn read_records(
        &self,
        _cancellation: &CancellationState,
    ) -> QueryEngineResult<Vec<QueryRecord>> {
        let mut records = Vec::new();
        self.runtime
            .visit_all_objects(|record| {
                if record.object_type == self.object_type {
                    records.push(object_record_to_query_record(&self.source, record));
                }
                Ok(())
            })
            .map_err(|error| self.source_unavailable(error.to_string()))?;
        Ok(records)
    }
}

fn object_record_to_query_record(source: &QuerySourceRef, record: &ObjectRecord) -> QueryRecord {
    QueryRecord::source_fact(
        source.clone(),
        record.object_type.name.clone(),
        record.id.as_str().to_owned(),
        StableOrderingKey::new(vec![record.id.as_str().to_owned()]),
        record.properties.clone(),
    )
    .with_source_version(record.version)
    .with_permission_scope(record.permission_scope.as_str())
}
