//! The Event Engine's storage trait over the event tables. Events are only ever inserted.

use crate::values::{self, columns, kind_from, kind_name, value_at};
use crate::SqliteStore;
use open_eqms_event_engine::errors::{EventEngineError, EventEngineResult, MetadataError};
use open_eqms_event_engine::storage::StorageProvider;
use open_eqms_event_engine::types::{
    AppendSequence, CausationId, CorrelationId, EventId, EventRecord, EventSource, EventTimestamp,
    EventTypeDefinition, EventTypeRef, ObjectId, PayloadConstraints, PayloadFieldDefinition,
};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::collections::{BTreeMap, BTreeSet};

fn failure(message: impl ToString) -> EventEngineError {
    EventEngineError::StorageProviderFailure {
        message: message.to_string(),
    }
}

fn exists(
    connection: &Connection,
    sql: &str,
    key: impl rusqlite::Params,
) -> rusqlite::Result<bool> {
    connection
        .prepare_cached(sql)?
        .query_row(key, |_| Ok(()))
        .optional()
        .map(|found| found.is_some())
}

pub(crate) fn put_type(
    connection: &Connection,
    definition: &EventTypeDefinition,
) -> rusqlite::Result<()> {
    let name = &definition.type_ref.name;
    let version = definition.type_ref.version;
    connection.execute(
        "INSERT INTO event_types VALUES (?1, ?2)",
        params![name, version],
    )?;
    for (key, field) in &definition.payload_fields {
        let constraints = &field.constraints;
        connection.execute(
            "INSERT INTO event_type_fields VALUES
             (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                name,
                version,
                key,
                field.name,
                kind_name(&field.kind),
                field.required,
                values::size(constraints.min_length)?,
                values::size(constraints.max_length)?,
                constraints.min_number,
                constraints.max_number,
                constraints.pattern,
            ],
        )?;
        for value in &constraints.allowed_enum_values {
            connection.execute(
                "INSERT INTO event_type_allowed VALUES (?1, ?2, ?3, ?4)",
                params![name, version, key, value],
            )?;
        }
    }
    Ok(())
}

fn get_type(
    connection: &Connection,
    type_ref: &EventTypeRef,
) -> rusqlite::Result<Option<EventTypeDefinition>> {
    let key = params![type_ref.name, type_ref.version];
    if !exists(
        connection,
        "SELECT 1 FROM event_types WHERE name = ?1 AND version = ?2",
        key,
    )? {
        return Ok(None);
    }
    let mut allowed: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut statement = connection.prepare_cached(
        "SELECT field, value FROM event_type_allowed
         WHERE name = ?1 AND version = ?2 ORDER BY field, value",
    )?;
    for pair in statement.query_map(key, |row| Ok((row.get(0)?, row.get(1)?)))? {
        let (field, value): (String, String) = pair?;
        allowed.entry(field).or_default().insert(value);
    }
    let mut fields = BTreeMap::new();
    let mut statement = connection.prepare_cached(
        "SELECT field, definition_name, kind, required, min_length, max_length, min_number,
                max_number, pattern
         FROM event_type_fields WHERE name = ?1 AND version = ?2 ORDER BY field",
    )?;
    let mut found = statement.query(key)?;
    while let Some(row) = found.next()? {
        let field: String = row.get(0)?;
        let kind: String = row.get(2)?;
        let constraints = PayloadConstraints {
            min_length: values::optional_size(row, 4)?,
            max_length: values::optional_size(row, 5)?,
            min_number: row.get(6)?,
            max_number: row.get(7)?,
            pattern: row.get(8)?,
            allowed_enum_values: allowed.remove(&field).unwrap_or_default(),
        };
        fields.insert(
            field,
            PayloadFieldDefinition::new(
                row.get::<_, String>(1)?,
                kind_from(2, &kind)?,
                row.get(3)?,
                constraints,
            ),
        );
    }
    Ok(Some(EventTypeDefinition::new(type_ref.clone(), fields)))
}

pub(crate) fn insert(connection: &Connection, record: &EventRecord) -> rusqlite::Result<()> {
    let sequence = values::signed(record.append_sequence.value())?;
    connection
        .prepare_cached("INSERT INTO events VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)")?
        .execute(params![
            sequence,
            record.id.as_str(),
            record.event_type.name,
            record.event_type.version,
            record.occurred_at.as_str(),
            record.recorded_at.as_str(),
            record.source.as_str(),
            record.correlation_id.as_ref().map(CorrelationId::as_str),
            record.causation_id.as_ref().map(CausationId::as_str),
        ])?;
    let mut statement = connection
        .prepare_cached("INSERT INTO event_payload VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)")?;
    for (name, value) in &record.payload {
        let (kind, text, number, boolean, language, blob) = columns(value);
        statement.execute(params![
            sequence, name, kind, text, number, boolean, language, blob
        ])?;
    }
    let mut statement =
        connection.prepare_cached("INSERT INTO event_object_refs VALUES (?1, ?2)")?;
    for object in &record.object_refs {
        statement.execute(params![sequence, object.as_str()])?;
    }
    Ok(())
}

fn read(connection: &Connection, sequence: i64) -> rusqlite::Result<Option<EventRecord>> {
    let head = connection
        .prepare_cached(
            "SELECT id, type_name, type_version, occurred_at, recorded_at, source,
                    correlation_id, causation_id
             FROM events WHERE append_sequence = ?1",
        )?
        .query_row([sequence], |row| {
            Ok((
                EventId::new(row.get::<_, String>(0)?),
                EventTypeRef::new(row.get::<_, String>(1)?, values::unsigned(row, 2)?),
                EventTimestamp::new(row.get::<_, String>(3)?),
                EventTimestamp::new(row.get::<_, String>(4)?),
                EventSource::new(row.get::<_, String>(5)?),
                row.get::<_, Option<String>>(6)?,
                row.get::<_, Option<String>>(7)?,
            ))
        })
        .optional()?;
    let Some((id, event_type, occurred, recorded, source, correlation, causation)) = head else {
        return Ok(None);
    };
    let payload = connection
        .prepare_cached(
            "SELECT name, kind, text, number, boolean, language, blob
             FROM event_payload WHERE append_sequence = ?1 ORDER BY name",
        )?
        .query_map([sequence], |row| {
            Ok((row.get::<_, String>(0)?, value_at(row, 1)?))
        })?
        .collect::<rusqlite::Result<BTreeMap<_, _>>>()?;
    let objects = connection
        .prepare_cached(
            "SELECT object_id FROM event_object_refs
             WHERE append_sequence = ?1 ORDER BY object_id",
        )?
        .query_map([sequence], |row| {
            Ok(ObjectId::new(row.get::<_, String>(0)?))
        })?
        .collect::<rusqlite::Result<BTreeSet<_>>>()?;
    let number =
        u64::try_from(sequence).map_err(|_| values::unreadable(0, "negative append sequence"))?;
    Ok(Some(EventRecord::new(
        id,
        event_type,
        AppendSequence::new(number),
        occurred,
        recorded,
        source,
        objects,
        payload,
        correlation.map(CorrelationId::new),
        causation.map(CausationId::new),
    )))
}

fn sequence_of(connection: &Connection, id: &EventId) -> rusqlite::Result<Option<i64>> {
    connection
        .prepare_cached("SELECT append_sequence FROM events WHERE id = ?1")?
        .query_row([id.as_str()], |row| row.get(0))
        .optional()
}

impl StorageProvider for SqliteStore {
    fn get_type(
        &self,
        event_type: &EventTypeRef,
    ) -> EventEngineResult<Option<EventTypeDefinition>> {
        let inner = self.lock().map_err(failure)?;
        get_type(&inner.connection, event_type).map_err(failure)
    }

    fn insert_type(&mut self, definition: EventTypeDefinition) -> EventEngineResult<()> {
        let mut inner = self.lock().map_err(failure)?;
        let transaction = inner
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(failure)?;
        if exists(
            &transaction,
            "SELECT 1 FROM event_types WHERE name = ?1 AND version = ?2",
            params![definition.type_ref.name, definition.type_ref.version],
        )
        .map_err(failure)?
        {
            return Err(EventEngineError::MalformedMetadata {
                failure: MetadataError::EventTypeAlreadyRegistered {
                    event_type: definition.type_ref,
                },
            });
        }
        put_type(&transaction, &definition).map_err(failure)?;
        transaction.commit().map_err(failure)
    }

    fn get_event(&self, event_id: &EventId) -> EventEngineResult<Option<EventRecord>> {
        let inner = self.lock().map_err(failure)?;
        match sequence_of(&inner.connection, event_id).map_err(failure)? {
            Some(sequence) => read(&inner.connection, sequence).map_err(failure),
            None => Ok(None),
        }
    }

    fn event_exists(&self, event_id: &EventId) -> EventEngineResult<bool> {
        let inner = self.lock().map_err(failure)?;
        Ok(sequence_of(&inner.connection, event_id)
            .map_err(failure)?
            .is_some())
    }

    fn append_event(&mut self, record: EventRecord) -> EventEngineResult<()> {
        let mut inner = self.lock().map_err(failure)?;
        let transaction = inner
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(failure)?;
        if sequence_of(&transaction, &record.id)
            .map_err(failure)?
            .is_some()
        {
            return Err(EventEngineError::DuplicateIdentity {
                event_id: record.id,
            });
        }
        let sequence = values::signed(record.append_sequence.value()).map_err(failure)?;
        if exists(
            &transaction,
            "SELECT 1 FROM events WHERE append_sequence = ?1",
            [sequence],
        )
        .map_err(failure)?
        {
            return Err(EventEngineError::AppendSequenceConflict {
                append_sequence: record.append_sequence,
            });
        }
        insert(&transaction, &record).map_err(failure)?;
        transaction.commit().map_err(failure)
    }

    fn read_sequence_range(
        &self,
        start: AppendSequence,
        max: usize,
    ) -> EventEngineResult<Vec<EventRecord>> {
        let inner = self.lock().map_err(failure)?;
        // A start or a size beyond what a file can hold asks for nothing, or for all.
        let Ok(start) = i64::try_from(start.value()) else {
            return Ok(Vec::new());
        };
        let max = i64::try_from(max).unwrap_or(i64::MAX);
        let sequences = inner
            .connection
            .prepare_cached(
                "SELECT append_sequence FROM events WHERE append_sequence >= ?1
                 ORDER BY append_sequence LIMIT ?2",
            )
            .map_err(failure)?
            .query_map(params![start, max], |row| row.get::<_, i64>(0))
            .map_err(failure)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(failure)?;
        let mut records = Vec::with_capacity(sequences.len());
        for sequence in sequences {
            records.extend(read(&inner.connection, sequence).map_err(failure)?);
        }
        Ok(records)
    }
}
