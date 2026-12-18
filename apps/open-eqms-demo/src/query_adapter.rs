use std::collections::{BTreeMap, BTreeSet};

use open_eqms_object_runtime::types::{ObjectRecord, ObjectTypeRef};
use open_eqms_query_engine::{
    CancellationState, ConsistencyBoundary, ConsistencyBoundaryUnavailable,
    ConsistencyBoundaryUnavailableReason, ConsistencySlot, ExecutableQuerySourceProvider,
    QueryEngineError, QueryEngineResult, QueryRecord, QuerySchema, QuerySourceProvider,
    QuerySourceRef, RecordRelation, SourceCapabilities, StableOrderingKey,
};
use open_eqms_runtime_contracts::{ObjectId, PropertyValue, PropertyValueKind};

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
    edges: Option<ReifiedEdges>,
    snapshot: Option<Vec<ObjectRecord>>,
}

/// Every record of this source carries its own Object identity under this field,
/// so a query can select a record by identity with an ordinary predicate.
pub const META_OBJECT_ID: &str = "meta.object_id";

/// Edges stored as Objects of their own (SPEC-008 R1), exposed as relations of the
/// records they connect. Each edge Object names its two ends and its kind in
/// properties; the kind becomes the relation type. Only edge Objects listed in
/// `readable` are used, so an edge the caller may not read never shows up.
pub struct ReifiedEdges {
    pub object_type: ObjectTypeRef,
    pub readable: BTreeSet<ObjectId>,
    pub from_property: String,
    pub to_property: String,
    pub kind_property: String,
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
            edges: None,
            snapshot: None,
        }
    }

    /// Adds relations derived from edge Objects (see `ReifiedEdges`).
    /// Reads the given past state instead of the live Object Runtime. Such a source
    /// answers `TemporalScope::PointInTime` queries; a live source answers only `Current`.
    pub fn as_of_snapshot(mut self, records: Vec<ObjectRecord>) -> Self {
        self.snapshot = Some(records);
        self
    }

    /// Reads only these records, which the caller has narrowed to what its query can select
    /// anyway (one identity, one name), instead of copying every record of the type.
    /// Authorization and the query's predicate apply to them as to any other.
    pub fn over(mut self, records: Vec<ObjectRecord>) -> Self {
        self.snapshot = Some(records);
        self
    }

    pub fn with_reified_edges(mut self, edges: ReifiedEdges) -> Self {
        self.edges = Some(edges);
        self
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
            traversal: true,
            temporal_scope: self.snapshot.is_some(),
            ..SourceCapabilities::none()
        }
    }

    fn describe_schema(&self) -> QueryEngineResult<QuerySchema> {
        let definition = self
            .runtime
            .get_object_type(&self.object_type)
            .map_err(|error| self.source_unavailable(error.to_string()))?;
        let mut fields = definition
            .properties
            .into_iter()
            .map(|(name, property)| (name, property.kind))
            .collect::<BTreeMap<_, _>>();
        fields.insert(META_OBJECT_ID.to_owned(), PropertyValueKind::Reference);
        Ok(QuerySchema { fields })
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
        // Only Objects of the queried type, and the edge Objects it may traverse, are
        // copied; everything else in the store is left where it is.
        let relevant = |record: &ObjectRecord| {
            record.object_type == self.object_type
                || self.edges.as_ref().is_some_and(|config| {
                    record.object_type == config.object_type && config.readable.contains(&record.id)
                })
        };
        let mut all = Vec::new();
        match &self.snapshot {
            Some(snapshot) => all.extend(snapshot.iter().filter(|r| relevant(r)).cloned()),
            None => self
                .runtime
                .visit_all_objects(|record| {
                    if relevant(record) {
                        all.push(record.clone());
                    }
                    Ok(())
                })
                .map_err(|error| self.source_unavailable(error.to_string()))?,
        }

        let mut records = Vec::new();
        // (from, relation type, to) triples read from edge Objects.
        let mut edges = Vec::<(String, String, String)>::new();
        for record in &all {
            if record.object_type == self.object_type {
                records.push(object_record_to_query_record(&self.source, record));
            } else if let Some(config) = &self.edges {
                if record.object_type == config.object_type && config.readable.contains(&record.id)
                {
                    if let Some(edge) = edge_from_record(config, record) {
                        edges.push(edge);
                    }
                }
            }
        }

        if !edges.is_empty() {
            let mut outgoing = BTreeMap::<String, Vec<RecordRelation>>::new();
            for (from, relation_type, to) in edges {
                outgoing
                    .entry(from)
                    .or_default()
                    .push(RecordRelation::new(relation_type, to));
            }
            for record in &mut records {
                if let Some(extra) = outgoing.remove(&record.record_id) {
                    record.relations.extend(extra);
                }
            }
        }
        Ok(records)
    }
}

fn edge_from_record(
    config: &ReifiedEdges,
    record: &ObjectRecord,
) -> Option<(String, String, String)> {
    let reference = |name: &str| match record.properties.get(name) {
        Some(PropertyValue::Reference(id)) => Some(id.as_str().to_owned()),
        _ => None,
    };
    let kind = match record.properties.get(&config.kind_property) {
        Some(PropertyValue::EnumValue(kind)) | Some(PropertyValue::DateTime(kind)) => kind.clone(),
        Some(PropertyValue::Text { value, .. }) => value.clone(),
        _ => return None,
    };
    Some((
        reference(&config.from_property)?,
        kind,
        reference(&config.to_property)?,
    ))
}

fn object_record_to_query_record(source: &QuerySourceRef, record: &ObjectRecord) -> QueryRecord {
    let mut fields = record.properties.clone();
    fields.insert(
        META_OBJECT_ID.to_owned(),
        PropertyValue::Reference(record.id.clone()),
    );
    QueryRecord::source_fact(
        source.clone(),
        record.object_type.name.clone(),
        record.id.as_str().to_owned(),
        StableOrderingKey::new(vec![record.id.as_str().to_owned()]),
        fields,
    )
    .with_relations(
        record.relations.iter().map(|relation| {
            RecordRelation::new(&relation.relation_type, relation.target_id.as_str())
        }),
    )
    .with_source_version(record.version)
    .with_permission_scope(record.permission_scope.as_str())
}
