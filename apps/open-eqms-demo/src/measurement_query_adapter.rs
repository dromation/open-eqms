//! Query Engine source over the values recorded on characteristic assignments.
//!
//! The Object Runtime keeps only the current value of an assignment. Every earlier value
//! lives in the demo's history library, one snapshot per `record-value` command. This
//! source presents those snapshots as measurement records, so that counts, minimum,
//! maximum and mean are computed by the Query Engine (grouping and aggregation), not by
//! hand in the application.
//!
//! Demo-level, like the history library itself (work log, open decision 12).

use std::collections::BTreeMap;

use open_eqms_query_engine::{
    CancellationState, ConsistencyBoundary, ConsistencyBoundaryUnavailable,
    ConsistencyBoundaryUnavailableReason, ConsistencySlot, ExecutableQuerySourceProvider,
    QueryEngineResult, QueryRecord, QuerySchema, QuerySourceProvider, QuerySourceRef,
    SourceCapabilities, StableOrderingKey,
};
use open_eqms_runtime_contracts::{ObjectId, PropertyValue, PropertyValueKind};

use crate::history::History;
use crate::quality_model::{ASSIGNMENT_TYPE, CHARACTERISTIC_TYPE, WRONG_VALUE_TYPE};

/// Source namespace of the measurement records.
pub const MEASUREMENT_SOURCE: &str = "quality.measurements";

/// Record type of every measurement record.
pub const MEASUREMENT_RECORD_TYPE: &str = "quality.measurement";

/// The history cause that marks a recorded value.
const RECORD_VALUE_CAUSE: &str = "record-value";

/// One recorded value: the assignment as it was right after a `record-value` command.
#[derive(Clone, Debug, PartialEq)]
pub struct Measurement {
    /// `<assignment>@<position>`, unique because a position holds one snapshot.
    pub id: String,
    pub assignment: String,
    pub characteristic: Option<String>,
    pub subject: Option<String>,
    pub position: u64,
    pub transaction: Option<String>,
    pub value: String,
    pub basis: String,
    /// Set only for a non-subjective value of a quantitative characteristic.
    pub numeric: Option<f64>,
    /// Which value of its assignment this is: 1 is the first one recorded.
    pub reading: u64,
    /// What the value was recorded with: the method, source or scale.
    pub reference: String,
    /// Why the value is wrong, when it was marked so.
    pub wrong: Option<String>,
    /// The instrument it was read from, when it was, and what that one's record said then.
    pub gauge: Option<String>,
    pub gauge_state: Option<String>,
    /// The day of the measurement, when it was given.
    pub date: Option<String>,
    /// The part, batch or order it was measured on, when that was said.
    pub sample: Option<String>,
    /// For a count: the number of units it was counted in.
    pub of: Option<u32>,
}

/// The values that count at `through`: every one recorded until then, without those marked
/// wrong until then. In history order.
pub fn measurements_from_history(history: &History, through: u64) -> Vec<Measurement> {
    let mut values = recorded_values(history, through);
    values.retain(|value| value.wrong.is_none());
    values
}

/// Every value recorded at or before `through`, the wrong ones too, in history order.
pub fn recorded_values(history: &History, through: u64) -> Vec<Measurement> {
    let wrong = history
        .entries()
        .iter()
        .take_while(|entry| entry.position <= through)
        .filter(|entry| entry.record.object_type.name == WRONG_VALUE_TYPE)
        .filter_map(|entry| {
            let properties = &entry.record.properties;
            let PropertyValue::Number(reading) = properties.get("reading")? else {
                return None;
            };
            Some((
                (text(properties.get("assignment")?)?, *reading as u64),
                text(properties.get("reason")?)?,
            ))
        })
        .collect::<BTreeMap<_, _>>();
    let mut readings = BTreeMap::<String, u64>::new();
    history
        .entries()
        .iter()
        .take_while(|entry| entry.position <= through)
        .filter(|entry| {
            entry.cause == RECORD_VALUE_CAUSE && entry.record.object_type.name == ASSIGNMENT_TYPE
        })
        .filter_map(|entry| {
            let properties = &entry.record.properties;
            let value = text(properties.get("value")?)?;
            let basis = properties
                .get("value_basis")
                .and_then(text)
                .unwrap_or_default();
            let characteristic = properties.get("characteristic").and_then(text);
            let quantitative = characteristic
                .as_ref()
                .and_then(|id| history.object_at(&ObjectId::new(id.as_str()), entry.position))
                .filter(|record| record.object_type.name == CHARACTERISTIC_TYPE)
                .and_then(|record| record.properties.get("value_space"))
                .and_then(text)
                .is_some_and(|space| space == "quantitative");
            let numeric = (quantitative && basis != "assessed")
                .then(|| value.parse::<f64>().ok())
                .flatten()
                .filter(|number| number.is_finite());
            let assignment = entry.record.id.as_str().to_owned();
            let reading = readings.entry(assignment.clone()).or_default();
            *reading += 1;
            let reading = *reading;
            Some(Measurement {
                id: format!("{}@{}", entry.record.id, entry.position),
                reading,
                reference: properties
                    .get("value_reference")
                    .and_then(text)
                    .unwrap_or_default(),
                wrong: wrong.get(&(assignment.clone(), reading)).cloned(),
                gauge: properties.get("value_gauge").and_then(text),
                gauge_state: properties.get("value_gauge_state").and_then(text),
                date: properties.get("value_date").and_then(text),
                sample: properties.get("value_sample").and_then(text),
                of: match properties.get("value_of") {
                    Some(PropertyValue::Number(of)) => Some(*of as u32),
                    _ => None,
                },
                assignment,
                characteristic,
                subject: properties.get("subject").and_then(text),
                position: entry.position,
                transaction: entry.transaction.clone(),
                value,
                basis,
                numeric,
            })
        })
        .collect()
}

fn text(value: &PropertyValue) -> Option<String> {
    match value {
        PropertyValue::Text { value, .. }
        | PropertyValue::EnumValue(value)
        | PropertyValue::DateTime(value) => Some(value.clone()),
        PropertyValue::Reference(id) => Some(id.as_str().to_owned()),
        PropertyValue::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// Read-only Query Engine source over a fixed list of measurements.
pub struct MeasurementQuerySource {
    source: QuerySourceRef,
    measurements: Vec<Measurement>,
}

impl MeasurementQuerySource {
    pub fn new(measurements: Vec<Measurement>) -> Self {
        Self {
            source: QuerySourceRef::new(MEASUREMENT_SOURCE),
            measurements,
        }
    }
}

impl QuerySourceProvider for MeasurementQuerySource {
    fn source_ref(&self) -> &QuerySourceRef {
        &self.source
    }

    fn capabilities(&self) -> SourceCapabilities {
        SourceCapabilities {
            predicates: true,
            projection: true,
            sorting: true,
            grouping: true,
            aggregation: true,
            ..SourceCapabilities::none()
        }
    }

    fn describe_schema(&self) -> QueryEngineResult<QuerySchema> {
        Ok(QuerySchema {
            fields: BTreeMap::from([
                ("assignment".to_owned(), PropertyValueKind::Reference),
                ("characteristic".to_owned(), PropertyValueKind::Reference),
                ("subject".to_owned(), PropertyValueKind::Reference),
                ("position".to_owned(), PropertyValueKind::Number),
                ("transaction".to_owned(), PropertyValueKind::Text),
                ("value".to_owned(), PropertyValueKind::Text),
                ("basis".to_owned(), PropertyValueKind::EnumValue),
                ("numeric".to_owned(), PropertyValueKind::Number),
                ("of".to_owned(), PropertyValueKind::Number),
                ("sample".to_owned(), PropertyValueKind::Text),
                ("date".to_owned(), PropertyValueKind::Text),
            ]),
        })
    }
}

impl ExecutableQuerySourceProvider for MeasurementQuerySource {
    fn consistency_boundary(&self) -> QueryEngineResult<ConsistencyBoundary> {
        // The measurements come from the demo's history library, which has no Runtime
        // marker of its own; the slot is reported as unavailable, like the other sources.
        Ok(ConsistencyBoundary::empty().with_object_runtime(ConsistencySlot::Unavailable(
            ConsistencyBoundaryUnavailable::new(
                ConsistencyBoundaryUnavailableReason::ComponentApiNotAvailable,
                "measurements are read from the demo history library, which has no revision marker",
            ),
        )))
    }

    fn read_records(
        &self,
        cancellation: &CancellationState,
    ) -> QueryEngineResult<Vec<QueryRecord>> {
        let mut records = Vec::with_capacity(self.measurements.len());
        for measurement in &self.measurements {
            cancellation.check_cancelled()?;
            records.push(measurement_to_query_record(&self.source, measurement));
        }
        Ok(records)
    }
}

fn measurement_to_query_record(source: &QuerySourceRef, measurement: &Measurement) -> QueryRecord {
    let reference = |id: &str| PropertyValue::Reference(ObjectId::new(id));
    let plain_text = |value: &str| PropertyValue::Text {
        value: value.to_owned(),
        language: None,
    };
    let mut fields = BTreeMap::from([
        ("assignment".to_owned(), reference(&measurement.assignment)),
        (
            "position".to_owned(),
            PropertyValue::Number(measurement.position as f64),
        ),
        ("value".to_owned(), plain_text(&measurement.value)),
        (
            "basis".to_owned(),
            PropertyValue::EnumValue(measurement.basis.clone()),
        ),
    ]);
    if let Some(of) = measurement.of {
        fields.insert("of".to_owned(), PropertyValue::Number(f64::from(of)));
    }
    if let Some(sample) = &measurement.sample {
        fields.insert("sample".to_owned(), plain_text(sample));
    }
    if let Some(date) = &measurement.date {
        fields.insert("date".to_owned(), plain_text(date));
    }
    if let Some(id) = &measurement.characteristic {
        fields.insert("characteristic".to_owned(), reference(id));
    }
    if let Some(id) = &measurement.subject {
        fields.insert("subject".to_owned(), reference(id));
    }
    if let Some(transaction) = &measurement.transaction {
        fields.insert("transaction".to_owned(), plain_text(transaction));
    }
    if let Some(number) = measurement.numeric {
        fields.insert("numeric".to_owned(), PropertyValue::Number(number));
    }
    QueryRecord::source_fact(
        source.clone(),
        MEASUREMENT_RECORD_TYPE,
        measurement.id.clone(),
        StableOrderingKey::new(vec![format!("{:012}", measurement.position)]),
        fields,
    )
}
