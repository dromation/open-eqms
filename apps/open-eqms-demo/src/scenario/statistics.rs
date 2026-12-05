//! Descriptive statistics over the values recorded on characteristic assignments: how
//! many values, how many of them numeric or subjective, and the minimum, maximum and mean
//! of the numeric ones. Every figure comes from Query Engine grouping and aggregation over
//! the measurement source; nothing is counted or averaged here by hand.
//!
//! Descriptive only. Capability indices, control limits and conformity to a requirement
//! are Statistics Engine and Rule Engine work, which need their own SPECs.

use super::*;
use crate::measurement_query_adapter::{
    measurements_from_history, MeasurementQuerySource, MEASUREMENT_RECORD_TYPE, MEASUREMENT_SOURCE,
};
use crate::quality_model::{ASSIGNMENT_TYPE, CHARACTERISTIC_TYPE, SUBJECT_TYPE};
use open_eqms_query_engine::{AggregationFunction, AggregationSpec, GroupSpec};
use open_eqms_security::SecurityEngine;

impl DemoApp {
    pub fn show_statistics(&mut self, at: Option<&str>) -> Result<String, String> {
        let note = self.view_note(at)?;
        let through = match at {
            Some(token) => self.resolve_point(token)?,
            None => self.history.last_position(),
        };
        let measurements = measurements_from_history(&self.history, through);
        let policy = demo_query_security_engine(
            MEASUREMENT_SOURCE,
            MEASUREMENT_RECORD_TYPE,
            measurements
                .iter()
                .map(|measurement| measurement.id.clone()),
        )?;
        let source = MeasurementQuerySource::new(measurements);

        let field = |name: &str| Some(name.to_owned());
        let mut per_assignment = BTreeMap::<String, BTreeMap<String, PropertyValue>>::new();
        for (predicate, aggregations) in [
            (
                None,
                vec![AggregationSpec::new(
                    AggregationFunction::Count,
                    None,
                    "values",
                )],
            ),
            (
                Some(Predicate::Exists {
                    field: "numeric".to_owned(),
                }),
                vec![
                    AggregationSpec::new(AggregationFunction::Count, None, "numeric"),
                    AggregationSpec::new(AggregationFunction::Min, field("numeric"), "min"),
                    AggregationSpec::new(AggregationFunction::Max, field("numeric"), "max"),
                    AggregationSpec::new(AggregationFunction::Average, field("numeric"), "mean"),
                ],
            ),
            (
                Some(Predicate::Equals {
                    field: "basis".to_owned(),
                    value: PropertyValue::EnumValue("assessed".to_owned()),
                }),
                vec![AggregationSpec::new(
                    AggregationFunction::Count,
                    None,
                    "assessed",
                )],
            ),
        ] {
            let result = aggregate_measurements(&source, &policy, predicate, aggregations)?;
            for item in result.items {
                let Some(PropertyValue::Reference(assignment)) = item.fields.get("assignment")
                else {
                    continue;
                };
                per_assignment
                    .entry(assignment.as_str().to_owned())
                    .or_default()
                    .extend(item.fields.clone());
            }
        }

        let mut output = format!("{note}Measurement statistics (recorded values)\n");
        if per_assignment.is_empty() {
            output.push_str("  no values recorded yet\n");
            return Ok(output);
        }
        let body = self.with_view(at, |app| {
            let mut body = String::new();
            for (assignment, fields) in &per_assignment {
                let reference = |name: &str| match fields.get(name) {
                    Some(PropertyValue::Reference(id)) => Some(id.as_str().to_owned()),
                    _ => None,
                };
                let name_of = |type_name: &str, id: Option<String>| {
                    id.and_then(|id| app.quality_text(type_name, &id, "name"))
                        .unwrap_or_else(|| "?".to_owned())
                };
                let _ = write!(
                    body,
                    "  {assignment} {} @ {}: {} value(s)",
                    name_of(CHARACTERISTIC_TYPE, reference("characteristic")),
                    name_of(SUBJECT_TYPE, reference("subject")),
                    count(fields.get("values"))
                );
                if count(fields.get("numeric")) > 0 {
                    let _ = write!(
                        body,
                        "; numeric {}: min {} max {} mean {}",
                        count(fields.get("numeric")),
                        number(fields.get("min")),
                        number(fields.get("max")),
                        number(fields.get("mean"))
                    );
                }
                if count(fields.get("assessed")) > 0 {
                    let _ = write!(
                        body,
                        "; assessed (subjective) {}",
                        count(fields.get("assessed"))
                    );
                }
                if let Some(requirement) =
                    app.quality_text(ASSIGNMENT_TYPE, assignment, "requirement")
                {
                    let _ = write!(body, "; requirement: {requirement}");
                }
                body.push('\n');
            }
            Ok(body)
        })?;
        output.push_str(&body);
        Ok(output)
    }
}

fn aggregate_measurements(
    source: &MeasurementQuerySource,
    policy: &SecurityEngine,
    predicate: Option<Predicate>,
    aggregations: Vec<AggregationSpec>,
) -> Result<QueryResult, String> {
    let mut query = QueryDefinition::new(
        QuerySourceRef::new(MEASUREMENT_SOURCE),
        TemporalScope::Current,
        None,
        PartialResultPolicy::AllowIncomplete,
        PresentationType::RecordSet,
    )
    .with_group(GroupSpec::new(
        ["assignment", "characteristic", "subject"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
    ))
    .with_aggregations(aggregations);
    if let Some(predicate) = predicate {
        query = query.with_predicate(predicate);
    }
    QueryEngine::new()
        .execute_one_shot(
            source,
            policy,
            QueryExecutionRequest {
                query,
                caller_context: QueryCallerPermissionContext::new(DEMO_CALLER_CONTEXT),
                result_id: QueryResultId::new("demo-measurement-statistics"),
                pagination: Pagination::unpaginated(),
            },
        )
        .map_err(|error| error.to_string())
}

fn count(value: Option<&PropertyValue>) -> u64 {
    match value {
        Some(PropertyValue::Number(number)) => *number as u64,
        _ => 0,
    }
}

/// At most four decimals, without trailing zeros, so the same input always prints the same.
fn number(value: Option<&PropertyValue>) -> String {
    match value {
        Some(PropertyValue::Number(number)) => {
            let text = format!("{number:.4}");
            let text = text.trim_end_matches('0').trim_end_matches('.');
            if text == "-0" {
                "0".to_owned()
            } else {
                text.to_owned()
            }
        }
        _ => "-".to_owned(),
    }
}
