use std::collections::BTreeMap;

use open_eqms_query_engine::{
    CancellationState, ConsistencyBoundary, ConsistencyBoundaryUnavailable,
    ConsistencyBoundaryUnavailableReason, ConsistencySlot, ExecutableQuerySourceProvider,
    QueryEngineError, QueryEngineResult, QueryRecord, QuerySchema, QuerySourceProvider,
    QuerySourceRef, RecordRelation, SourceCapabilities, StableOrderingKey,
};
use open_eqms_runtime_contracts::{PropertyValue, PropertyValueKind};
use open_eqms_transaction_engine::types::{AppendIndex, PriorReference, TransactionRecord};

use crate::scenario::DemoTransactionEngine;

/// Record type reported for every Transaction record from this source.
pub const TRANSACTION_RECORD_TYPE: &str = "transaction";

/// Relation type linking a Transaction to the Transaction it follows.
pub const PRIOR_RELATION: &str = "prior";

const TRANSACTION_PAGE_SIZE: usize = 100;

/// Read-only Query Engine source backed by the demo's Transaction Engine instance.
///
/// Reads only through Transaction Engine's public `read_append_index_range`
/// operation (SPEC-003); it never touches transaction storage.
pub struct TransactionEngineQuerySource {
    source: QuerySourceRef,
    engine: DemoTransactionEngine,
}

impl TransactionEngineQuerySource {
    pub fn new(source: QuerySourceRef, engine: DemoTransactionEngine) -> Self {
        Self { source, engine }
    }

    fn source_unavailable(&self, message: impl Into<String>) -> QueryEngineError {
        QueryEngineError::SourceUnavailable {
            source: self.source.clone(),
            message: message.into(),
        }
    }
}

impl QuerySourceProvider for TransactionEngineQuerySource {
    fn source_ref(&self) -> &QuerySourceRef {
        &self.source
    }

    fn capabilities(&self) -> SourceCapabilities {
        SourceCapabilities {
            predicates: true,
            projection: true,
            sorting: true,
            traversal: true,
            ..SourceCapabilities::none()
        }
    }

    fn describe_schema(&self) -> QueryEngineResult<QuerySchema> {
        Ok(QuerySchema {
            fields: BTreeMap::from([
                ("transaction_id".to_owned(), PropertyValueKind::Text),
                ("object_id".to_owned(), PropertyValueKind::Reference),
                ("operation".to_owned(), PropertyValueKind::EnumValue),
                ("level".to_owned(), PropertyValueKind::EnumValue),
                ("actor".to_owned(), PropertyValueKind::Text),
                ("device".to_owned(), PropertyValueKind::Text),
                ("edit_timestamp".to_owned(), PropertyValueKind::DateTime),
                ("base_version".to_owned(), PropertyValueKind::Number),
                ("resulting_version".to_owned(), PropertyValueKind::Number),
                ("transaction_sequence".to_owned(), PropertyValueKind::Number),
                ("transaction_hash".to_owned(), PropertyValueKind::Text),
                ("append_index".to_owned(), PropertyValueKind::Number),
                (
                    "server_receipt_time".to_owned(),
                    PropertyValueKind::DateTime,
                ),
                ("prior_reference".to_owned(), PropertyValueKind::Text),
                ("prior_transaction_hash".to_owned(), PropertyValueKind::Text),
            ]),
        })
    }
}

impl ExecutableQuerySourceProvider for TransactionEngineQuerySource {
    fn consistency_boundary(&self) -> QueryEngineResult<ConsistencyBoundary> {
        // Transaction Engine has no public "committed-through Append Index" API
        // yet; ADR-0005 point 9 scopes that to its own future SPEC amendment.
        Ok(
            ConsistencyBoundary::empty().with_transaction_engine(ConsistencySlot::Unavailable(
                ConsistencyBoundaryUnavailable::new(
                    ConsistencyBoundaryUnavailableReason::ComponentApiNotAvailable,
                    "transaction-engine has no public committed-through append-index API yet (ADR-0005 point 9)",
                ),
            )),
        )
    }

    fn read_records(
        &self,
        cancellation: &CancellationState,
    ) -> QueryEngineResult<Vec<QueryRecord>> {
        let mut records = Vec::new();
        let mut start = Some(AppendIndex::first());
        while let Some(current) = start {
            cancellation.check_cancelled()?;
            let range = self
                .engine
                .read_append_index_range(current, TRANSACTION_PAGE_SIZE)
                .map_err(|error| self.source_unavailable(error.to_string()))?;
            records.extend(
                range
                    .transactions
                    .iter()
                    .map(|transaction| transaction_to_query_record(&self.source, transaction)),
            );
            start = range.next_start;
        }
        Ok(records)
    }
}

fn transaction_to_query_record(
    source: &QuerySourceRef,
    transaction: &TransactionRecord,
) -> QueryRecord {
    let mut fields = BTreeMap::from([
        (
            "transaction_id".to_owned(),
            text_value(&transaction.id.to_string()),
        ),
        (
            "object_id".to_owned(),
            PropertyValue::Reference(transaction.object_id.clone()),
        ),
        (
            "operation".to_owned(),
            PropertyValue::EnumValue(transaction.operation.as_str().to_owned()),
        ),
        (
            "level".to_owned(),
            PropertyValue::EnumValue(transaction.level.as_str().to_owned()),
        ),
        ("actor".to_owned(), text_value(transaction.actor.as_str())),
        ("device".to_owned(), text_value(transaction.device.as_str())),
        (
            "edit_timestamp".to_owned(),
            PropertyValue::DateTime(transaction.edit_timestamp.as_str().to_owned()),
        ),
        (
            "base_version".to_owned(),
            PropertyValue::Number(transaction.base_version.value() as f64),
        ),
        (
            "resulting_version".to_owned(),
            PropertyValue::Number(transaction.resulting_version.value() as f64),
        ),
    ]);
    if let Some(sequence) = transaction.transaction_sequence {
        fields.insert(
            "transaction_sequence".to_owned(),
            PropertyValue::Number(sequence.value() as f64),
        );
    }
    if let Some(hash) = &transaction.transaction_hash {
        fields.insert("transaction_hash".to_owned(), text_value(hash.as_str()));
    }
    fields.insert(
        "append_index".to_owned(),
        PropertyValue::Number(transaction.append_index.value() as f64),
    );
    if let Some(receipt) = &transaction.server_receipt_time {
        fields.insert(
            "server_receipt_time".to_owned(),
            PropertyValue::DateTime(receipt.as_str().to_owned()),
        );
    }
    match &transaction.prior_reference {
        Some(PriorReference::Transaction(id)) => {
            fields.insert(
                "prior_reference".to_owned(),
                text_value(&format!("transaction:{id}")),
            );
        }
        Some(PriorReference::Event(id)) => {
            fields.insert(
                "prior_reference".to_owned(),
                text_value(&format!("event:{id}")),
            );
        }
        None => {}
    }
    if let Some(hash) = &transaction.prior_transaction_hash {
        fields.insert(
            "prior_transaction_hash".to_owned(),
            text_value(hash.as_str()),
        );
    }

    let mut record = QueryRecord::source_fact(
        source.clone(),
        TRANSACTION_RECORD_TYPE,
        transaction.id.to_string(),
        StableOrderingKey::new(vec![format!("{:020}", transaction.append_index.value())]),
        fields,
    )
    .with_source_version(transaction.resulting_version);
    // A prior Transaction is an edge, so the chain can be traversed in either direction.
    if let Some(PriorReference::Transaction(prior)) = &transaction.prior_reference {
        record = record.with_relations([RecordRelation::new(PRIOR_RELATION, prior.to_string())]);
    }
    if let Some(hash) = &transaction.transaction_hash {
        record = record.with_integrity(hash.as_str());
    }
    record
}

fn text_value(value: &str) -> PropertyValue {
    PropertyValue::Text {
        value: value.to_owned(),
        language: None,
    }
}
