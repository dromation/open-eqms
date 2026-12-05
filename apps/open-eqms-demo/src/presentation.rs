use crate::event_query_adapter::EVENT_META_PREFIX;
use open_eqms_object_runtime::types::ObjectRecord;
use open_eqms_process_engine::TransitionOutcome;
use open_eqms_query_engine::{ConsistencySlot, QueryCompleteness, QueryResult, QueryResultItem};
use open_eqms_runtime_contracts::{ObjectId, PropertyValue};
use std::fmt::Write;

pub fn render_transition(outcome: &TransitionOutcome) -> String {
    let mut output = String::new();
    let _ = writeln!(
        output,
        "Transition {} ({})",
        outcome.object_id,
        outcome.definition_id.as_str()
    );
    let _ = writeln!(
        output,
        "  prior_node: {}",
        outcome
            .prior_node
            .as_ref()
            .map(|node| node.as_str())
            .unwrap_or("none")
    );
    let _ = writeln!(output, "  new_node: {}", outcome.new_node.as_str());
    let _ = writeln!(output, "  transaction_id: {}", outcome.transaction_id);
    let _ = writeln!(
        output,
        "  event_id: {}",
        outcome
            .event_id
            .as_ref()
            .map(|id| id.to_string())
            .unwrap_or_else(|| "none".to_owned())
    );
    let _ = writeln!(
        output,
        "  consistency_status: {:?}",
        outcome.consistency_status
    );
    if let Some(guidance) = &outcome.recovery_guidance {
        let _ = writeln!(output, "  recovery_guidance: {guidance}");
    }
    output
}

pub fn render_transaction_chain(
    transaction_id: &str,
    direction: &str,
    depth: usize,
    result: &QueryResult,
) -> String {
    let mut output = String::new();
    let _ = writeln!(
        output,
        "Transaction chain {direction} from {transaction_id} (depth {depth})"
    );
    for item in &result.items {
        let level = item
            .traversal
            .as_ref()
            .map(|position| position.depth)
            .unwrap_or_default();
        let _ = writeln!(
            output,
            "  depth {level}  {}  {}  {}  object {}  {}",
            field_text(item, "transaction_id"),
            field_text(item, "level"),
            field_text(item, "operation"),
            field_text(item, "object_id"),
            field_text(item, "edit_timestamp"),
        );
    }
    output
}

pub fn render_query_result(result: &QueryResult) -> String {
    let mut output = String::new();
    let _ = writeln!(output, "Query {}", result.id.as_str());
    let _ = writeln!(
        output,
        "consistency boundary: object-runtime={} event-engine={} transaction-engine={}",
        slot_state(result.consistency_boundary.object_runtime()),
        slot_state(result.consistency_boundary.event_engine()),
        slot_state(result.consistency_boundary.transaction_engine())
    );
    let _ = writeln!(
        output,
        "completeness: {}",
        render_completeness(&result.completeness)
    );
    let _ = writeln!(output, "items ({}):", result.items.len());
    if result.items.is_empty() {
        output.push_str("  none\n");
    } else {
        for item in &result.items {
            let _ = writeln!(
                output,
                "  {} [{:?}]",
                item.provenance
                    .source_record_ids
                    .iter()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(","),
                item.classification
            );
            for (name, value) in &item.fields {
                let _ = writeln!(output, "    {name}: {}", render_property_value(value));
            }
        }
    }
    output
}

fn slot_state<T>(slot: &ConsistencySlot<T>) -> &'static str {
    match slot {
        ConsistencySlot::NotRequested => "not-requested",
        ConsistencySlot::Unavailable(_) => "unavailable",
        ConsistencySlot::Available(_) => "available",
    }
}

fn render_completeness(completeness: &QueryCompleteness) -> String {
    match completeness {
        QueryCompleteness::Complete => "complete".to_owned(),
        QueryCompleteness::Incomplete { reason } => format!("incomplete ({reason})"),
    }
}

pub fn render_asset(asset: &ObjectRecord) -> String {
    render_object(&format!("Asset {}", asset.id), asset)
}

pub fn render_object(title: &str, asset: &ObjectRecord) -> String {
    let mut output = String::new();
    let _ = writeln!(output, "{title}");
    let _ = writeln!(
        output,
        "object_type: {}@{}",
        asset.object_type.name, asset.object_type.version
    );
    let _ = writeln!(output, "version: {}", asset.version.value());
    let _ = writeln!(
        output,
        "lifecycle_state: {}",
        asset.lifecycle_state.as_str()
    );
    let _ = writeln!(
        output,
        "permission_scope: {}",
        asset.permission_scope.as_str()
    );
    let _ = writeln!(output, "owner: {}", asset.ownership.owner);
    output.push_str("properties:\n");
    for (name, value) in &asset.properties {
        let _ = writeln!(output, "  {name}: {}", render_property_value(value));
    }
    output.push_str("relations:\n");
    if asset.relations.is_empty() {
        output.push_str("  none\n");
    } else {
        for relation in &asset.relations {
            let _ = writeln!(
                output,
                "  {} -> {}",
                relation.relation_type, relation.target_id
            );
        }
    }
    output
}

pub fn render_timeline(
    asset_id: &ObjectId,
    events: &QueryResult,
    transactions: &QueryResult,
) -> String {
    let mut output = String::new();
    let _ = writeln!(output, "Timeline {asset_id}");

    let _ = writeln!(
        output,
        "Events ({}; Query Engine authorized read):",
        events.items.len()
    );
    if events.items.is_empty() {
        output.push_str("  none\n");
    } else {
        for item in &events.items {
            let _ = writeln!(
                output,
                "  event {} {} {}@{} occurred_at={} recorded_at={} source={}",
                field_text(item, "meta.append_sequence"),
                record_id(item),
                field_text(item, "meta.event_type"),
                field_text(item, "meta.event_type_version"),
                field_text(item, "meta.occurred_at"),
                field_text(item, "meta.recorded_at"),
                field_text(item, "meta.source"),
            );
            for (name, value) in &item.fields {
                if name.starts_with(EVENT_META_PREFIX) {
                    continue;
                }
                let _ = writeln!(output, "    {name}: {}", render_property_value(value));
            }
        }
    }

    let _ = writeln!(
        output,
        "Transactions ({}; Query Engine authorized read):",
        transactions.items.len()
    );
    if transactions.items.is_empty() {
        output.push_str("  none\n");
    } else {
        for item in &transactions.items {
            let _ = writeln!(
                output,
                "  transaction {} {} level={} operation={}",
                field_text(item, "append_index"),
                record_id(item),
                field_text(item, "level"),
                field_text(item, "operation"),
            );
            let _ = writeln!(
                output,
                "    versions: {} -> {}",
                field_text(item, "base_version"),
                field_text(item, "resulting_version")
            );
            for (label, field) in [
                ("edit_timestamp", "edit_timestamp"),
                ("transaction_sequence", "transaction_sequence"),
                ("server_receipt_time", "server_receipt_time"),
                ("prior_reference", "prior_reference"),
                ("prior_transaction_hash", "prior_transaction_hash"),
                ("transaction_hash", "transaction_hash"),
            ] {
                let _ = writeln!(output, "    {label}: {}", field_text(item, field));
            }
        }
    }

    output
}

fn field_text(item: &QueryResultItem, name: &str) -> String {
    item.fields
        .get(name)
        .map(render_property_value)
        .unwrap_or_else(|| "none".to_owned())
}

fn record_id(item: &QueryResultItem) -> String {
    item.provenance
        .source_record_ids
        .iter()
        .next()
        .cloned()
        .unwrap_or_else(|| "none".to_owned())
}

pub(crate) fn render_property_value(value: &PropertyValue) -> String {
    match value {
        PropertyValue::Text { value, language } => match language {
            Some(language) => format!("{value} [{language}]"),
            None => value.clone(),
        },
        PropertyValue::LocalizedTextKey(value)
        | PropertyValue::DateTime(value)
        | PropertyValue::EnumValue(value)
        | PropertyValue::AttachmentReference(value) => value.clone(),
        PropertyValue::Number(value) => value.to_string(),
        PropertyValue::Boolean(value) => value.to_string(),
        PropertyValue::Reference(object_id) => object_id.to_string(),
        PropertyValue::BinaryBlob(value) => format!("<{} bytes>", value.len()),
    }
}
