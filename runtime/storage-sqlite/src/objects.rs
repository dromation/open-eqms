//! The Object Runtime's storage trait over the object tables.

use crate::values::{self, columns, kind_from, kind_name, value_at};
use crate::{PendingUnit, SqliteStore};
use open_eqms_object_runtime::errors::{ObjectRuntimeError, ObjectRuntimeResult};
use open_eqms_object_runtime::storage::StorageProvider;
use open_eqms_object_runtime::types::{
    AttachmentSetRef, CommentThreadRef, ExternalReference, LifecycleState, ObjectId, ObjectRecord,
    ObjectTypeDefinition, ObjectTypeRef, OwnershipInfo, PermissionScopeRef, PropertyDefinition,
    Relation, RelationCardinality, RelationDefinition, RetentionRuleRef, StructuralConstraints,
    Version,
};
use open_eqms_runtime_contracts::UnitOfWork;
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::collections::{BTreeMap, BTreeSet};

fn failure(message: impl ToString) -> ObjectRuntimeError {
    ObjectRuntimeError::StorageProviderFailure {
        message: message.to_string(),
    }
}

pub(crate) fn put_type(
    connection: &Connection,
    definition: &ObjectTypeDefinition,
) -> rusqlite::Result<()> {
    let name = &definition.type_ref.name;
    let version = definition.type_ref.version;
    for table in [
        "object_type_allowed",
        "object_type_properties",
        "object_type_relations",
        "object_types",
    ] {
        connection.execute(
            &format!("DELETE FROM {table} WHERE name = ?1 AND version = ?2"),
            params![name, version],
        )?;
    }
    connection.execute(
        "INSERT INTO object_types VALUES (?1, ?2, ?3)",
        params![name, version, definition.migration_marker],
    )?;
    for (key, property) in &definition.properties {
        let constraints = &property.constraints;
        connection.execute(
            "INSERT INTO object_type_properties VALUES
             (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                name,
                version,
                key,
                property.name,
                kind_name(&property.kind),
                property.required,
                values::size(constraints.min_length)?,
                values::size(constraints.max_length)?,
                constraints.min_number,
                constraints.max_number,
                constraints.pattern,
            ],
        )?;
        for value in &constraints.allowed_enum_values {
            connection.execute(
                "INSERT INTO object_type_allowed VALUES (?1, ?2, ?3, ?4)",
                params![name, version, key, value],
            )?;
        }
    }
    for (key, relation) in &definition.relations {
        connection.execute(
            "INSERT INTO object_type_relations VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                name,
                version,
                key,
                relation.relation_type,
                values::signed(relation.cardinality.min as u64)?,
                values::size(relation.cardinality.max)?,
            ],
        )?;
    }
    Ok(())
}

fn get_type(
    connection: &Connection,
    type_ref: &ObjectTypeRef,
) -> rusqlite::Result<Option<ObjectTypeDefinition>> {
    let key = params![type_ref.name, type_ref.version];
    let Some(migration_marker) = connection
        .query_row(
            "SELECT migration_marker FROM object_types WHERE name = ?1 AND version = ?2",
            key,
            |row| row.get::<_, Option<String>>(0),
        )
        .optional()?
    else {
        return Ok(None);
    };
    let mut allowed: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut statement = connection.prepare_cached(
        "SELECT property, value FROM object_type_allowed
         WHERE name = ?1 AND version = ?2 ORDER BY property, value",
    )?;
    for pair in statement.query_map(key, |row| Ok((row.get(0)?, row.get(1)?)))? {
        let (property, value): (String, String) = pair?;
        allowed.entry(property).or_default().insert(value);
    }
    let mut properties = BTreeMap::new();
    let mut statement = connection.prepare_cached(
        "SELECT property, definition_name, kind, required, min_length, max_length, min_number,
                max_number, pattern
         FROM object_type_properties WHERE name = ?1 AND version = ?2 ORDER BY property",
    )?;
    let mut found = statement.query(key)?;
    while let Some(row) = found.next()? {
        let property: String = row.get(0)?;
        let kind: String = row.get(2)?;
        let constraints = StructuralConstraints {
            min_length: values::optional_size(row, 4)?,
            max_length: values::optional_size(row, 5)?,
            min_number: row.get(6)?,
            max_number: row.get(7)?,
            pattern: row.get(8)?,
            allowed_enum_values: allowed.remove(&property).unwrap_or_default(),
        };
        properties.insert(
            property,
            PropertyDefinition::new(
                row.get::<_, String>(1)?,
                kind_from(2, &kind)?,
                row.get(3)?,
                constraints,
            ),
        );
    }
    let mut relations = BTreeMap::new();
    let mut statement = connection.prepare_cached(
        "SELECT relation, relation_type, min, max FROM object_type_relations
         WHERE name = ?1 AND version = ?2 ORDER BY relation",
    )?;
    let mut found = statement.query(key)?;
    while let Some(row) = found.next()? {
        relations.insert(
            row.get::<_, String>(0)?,
            RelationDefinition::new(
                row.get::<_, String>(1)?,
                RelationCardinality::new(values::unsigned(row, 2)?, values::optional_size(row, 3)?),
            ),
        );
    }
    Ok(Some(ObjectTypeDefinition::new(
        type_ref.clone(),
        properties,
        relations,
        migration_marker,
    )))
}

/// The rows of a record that hang on its identity.
fn insert_parts(connection: &Connection, record: &ObjectRecord) -> rusqlite::Result<()> {
    let id = record.id.as_str();
    let mut statement = connection.prepare_cached("INSERT INTO object_users VALUES (?1, ?2)")?;
    for user in &record.ownership.responsible_users {
        statement.execute(params![id, user.as_str()])?;
    }
    let mut statement = connection
        .prepare_cached("INSERT INTO object_properties VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)")?;
    for (name, value) in &record.properties {
        let (kind, text, number, boolean, language, blob) = columns(value);
        statement.execute(params![
            id, name, kind, text, number, boolean, language, blob
        ])?;
    }
    let mut statement =
        connection.prepare_cached("INSERT INTO object_relations VALUES (?1, ?2, ?3)")?;
    for relation in &record.relations {
        statement.execute(params![
            id,
            relation.relation_type,
            relation.target_id.as_str()
        ])?;
    }
    let mut statement =
        connection.prepare_cached("INSERT INTO object_external_refs VALUES (?1, ?2, ?3)")?;
    for reference in &record.external_references {
        statement.execute(params![id, reference.system, reference.key])?;
    }
    Ok(())
}

/// Writes a new record. The caller holds the transaction.
pub(crate) fn insert(connection: &Connection, record: &ObjectRecord) -> rusqlite::Result<()> {
    connection
        .prepare_cached("INSERT INTO objects VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)")?
        .execute(params![
            record.id.as_str(),
            record.object_type.name,
            record.object_type.version,
            values::signed(record.version.value())?,
            record.lifecycle_state.as_str(),
            record.ownership.owner.as_str(),
            record.permission_scope.as_str(),
            record.retention_rule.as_ref().map(RetentionRuleRef::as_str),
            record.comments_ref.as_ref().map(CommentThreadRef::as_str),
            record
                .attachments_ref
                .as_ref()
                .map(AttachmentSetRef::as_str),
        ])?;
    insert_parts(connection, record)
}

fn stored_version(connection: &Connection, id: &ObjectId) -> rusqlite::Result<Option<Version>> {
    connection
        .prepare_cached("SELECT version FROM objects WHERE id = ?1")?
        .query_row([id.as_str()], |row| {
            Ok(Version::new(values::unsigned(row, 0)?))
        })
        .optional()
}

/// Says why a record with this expected version cannot be replaced, if it cannot.
pub(crate) fn expect_version(
    connection: &Connection,
    id: &ObjectId,
    expected: Version,
) -> ObjectRuntimeResult<()> {
    match stored_version(connection, id).map_err(failure)? {
        None => Err(ObjectRuntimeError::ObjectNotFound {
            object_id: id.clone(),
        }),
        Some(actual) if actual != expected => Err(ObjectRuntimeError::VersionConflict {
            object_id: id.clone(),
            expected,
            actual,
        }),
        Some(_) => Ok(()),
    }
}

/// Replaces a record where the stored version is the expected one. The caller holds the
/// transaction.
pub(crate) fn replace(
    connection: &Connection,
    record: &ObjectRecord,
    expected: Version,
) -> ObjectRuntimeResult<()> {
    let id = record.id.as_str();
    let write = || -> rusqlite::Result<usize> {
        connection
            .prepare_cached(
                "UPDATE objects SET type_name = ?3, type_version = ?4, version = ?5,
                 lifecycle_state = ?6, owner = ?7, permission_scope = ?8, retention_rule = ?9,
                 comments_ref = ?10, attachments_ref = ?11 WHERE id = ?1 AND version = ?2",
            )?
            .execute(params![
                id,
                values::signed(expected.value())?,
                record.object_type.name,
                record.object_type.version,
                values::signed(record.version.value())?,
                record.lifecycle_state.as_str(),
                record.ownership.owner.as_str(),
                record.permission_scope.as_str(),
                record.retention_rule.as_ref().map(RetentionRuleRef::as_str),
                record.comments_ref.as_ref().map(CommentThreadRef::as_str),
                record
                    .attachments_ref
                    .as_ref()
                    .map(AttachmentSetRef::as_str),
            ])
    };
    if write().map_err(failure)? == 0 {
        // Nothing matched: either there is no such record or it has moved on.
        expect_version(connection, &record.id, expected)?;
        return Err(failure(format!("object was not replaced: {id}")));
    }
    let rewrite = || -> rusqlite::Result<()> {
        for table in [
            "object_users",
            "object_properties",
            "object_relations",
            "object_external_refs",
        ] {
            connection
                .prepare_cached(&format!("DELETE FROM {table} WHERE object_id = ?1"))?
                .execute([id])?;
        }
        insert_parts(connection, record)
    };
    rewrite().map_err(failure)
}

fn read(connection: &Connection, id: &ObjectId) -> rusqlite::Result<Option<ObjectRecord>> {
    let key = [id.as_str()];
    let head = connection
        .prepare_cached(
            "SELECT type_name, type_version, version, lifecycle_state, owner, permission_scope,
                    retention_rule, comments_ref, attachments_ref
             FROM objects WHERE id = ?1",
        )?
        .query_row(key, |row| {
            Ok((
                ObjectTypeRef::new(row.get::<_, String>(0)?, values::unsigned(row, 1)?),
                Version::new(values::unsigned(row, 2)?),
                LifecycleState::new(row.get::<_, String>(3)?),
                ObjectId::new(row.get::<_, String>(4)?),
                PermissionScopeRef::new(row.get::<_, String>(5)?),
                row.get::<_, Option<String>>(6)?,
                row.get::<_, Option<String>>(7)?,
                row.get::<_, Option<String>>(8)?,
            ))
        })
        .optional()?;
    let Some((object_type, version, state, owner, scope, retention, comments, attachments)) = head
    else {
        return Ok(None);
    };
    let users = connection
        .prepare_cached("SELECT user_id FROM object_users WHERE object_id = ?1 ORDER BY user_id")?
        .query_map(key, |row| Ok(ObjectId::new(row.get::<_, String>(0)?)))?
        .collect::<rusqlite::Result<BTreeSet<_>>>()?;
    let properties = connection
        .prepare_cached(
            "SELECT name, kind, text, number, boolean, language, blob
             FROM object_properties WHERE object_id = ?1 ORDER BY name",
        )?
        .query_map(key, |row| Ok((row.get::<_, String>(0)?, value_at(row, 1)?)))?
        .collect::<rusqlite::Result<BTreeMap<_, _>>>()?;
    let relations = connection
        .prepare_cached(
            "SELECT relation_type, target_id FROM object_relations
             WHERE object_id = ?1 ORDER BY relation_type, target_id",
        )?
        .query_map(key, |row| {
            Ok(Relation::new(
                row.get::<_, String>(0)?,
                ObjectId::new(row.get::<_, String>(1)?),
            ))
        })?
        .collect::<rusqlite::Result<BTreeSet<_>>>()?;
    let external = connection
        .prepare_cached(
            "SELECT system, key FROM object_external_refs
             WHERE object_id = ?1 ORDER BY system, key",
        )?
        .query_map(key, |row| {
            Ok(ExternalReference::new(
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
            ))
        })?
        .collect::<rusqlite::Result<BTreeSet<_>>>()?;
    Ok(Some(ObjectRecord::new(
        id.clone(),
        object_type,
        properties,
        relations,
        state,
        OwnershipInfo::new(owner, users),
        scope,
        version,
        retention.map(RetentionRuleRef::new),
        external,
        comments.map(CommentThreadRef::new),
        attachments.map(AttachmentSetRef::new),
    )))
}

fn not_active(unit_of_work: &UnitOfWork) -> ObjectRuntimeError {
    failure(format!("unit of work is not active: {unit_of_work}"))
}

impl StorageProvider for SqliteStore {
    fn get_type(
        &self,
        object_type: &ObjectTypeRef,
    ) -> ObjectRuntimeResult<Option<ObjectTypeDefinition>> {
        let inner = self.lock().map_err(failure)?;
        get_type(&inner.connection, object_type).map_err(failure)
    }

    fn put_type(&mut self, definition: ObjectTypeDefinition) -> ObjectRuntimeResult<()> {
        let mut inner = self.lock().map_err(failure)?;
        let transaction = inner
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(failure)?;
        put_type(&transaction, &definition).map_err(failure)?;
        transaction.commit().map_err(failure)
    }

    fn get_object(&self, object_id: &ObjectId) -> ObjectRuntimeResult<Option<ObjectRecord>> {
        let inner = self.lock().map_err(failure)?;
        read(&inner.connection, object_id).map_err(failure)
    }

    fn insert_object(&mut self, record: ObjectRecord) -> ObjectRuntimeResult<()> {
        let mut inner = self.lock().map_err(failure)?;
        let transaction = inner
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(failure)?;
        if stored_version(&transaction, &record.id)
            .map_err(failure)?
            .is_some()
        {
            return Err(ObjectRuntimeError::DuplicateIdentity {
                object_id: record.id,
            });
        }
        insert(&transaction, &record).map_err(failure)?;
        transaction.commit().map_err(failure)
    }

    fn replace_object(
        &mut self,
        record: ObjectRecord,
        expected_version: Version,
    ) -> ObjectRuntimeResult<()> {
        let mut inner = self.lock().map_err(failure)?;
        let transaction = inner
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(failure)?;
        replace(&transaction, &record, expected_version)?;
        transaction.commit().map_err(failure)
    }

    fn begin_unit_of_work(&mut self, unit_of_work: &UnitOfWork) -> ObjectRuntimeResult<()> {
        self.begin(unit_of_work).map_err(failure)
    }

    fn replace_object_in_unit_of_work(
        &mut self,
        unit_of_work: &UnitOfWork,
        record: ObjectRecord,
        expected_version: Version,
    ) -> ObjectRuntimeResult<()> {
        let mut inner = self.lock().map_err(failure)?;
        expect_version(&inner.connection, &record.id, expected_version)?;
        match &mut inner.pending {
            Some(pending) if pending.unit_of_work == *unit_of_work => {
                pending.objects.push((record, expected_version));
                Ok(())
            }
            _ => Err(not_active(unit_of_work)),
        }
    }

    fn commit_unit_of_work(&mut self, unit_of_work: &UnitOfWork) -> ObjectRuntimeResult<()> {
        let mut inner = self.lock().map_err(failure)?;
        let inner = &mut *inner;
        let pending = match &inner.pending {
            Some(pending) if pending.unit_of_work == *unit_of_work => pending,
            _ => return Err(not_active(unit_of_work)),
        };
        if !pending.transactions.is_empty() {
            return Err(failure(
                "a unit of work with transactions needs the shared commit",
            ));
        }
        // One SQLite transaction: all the staged writes or none of them.
        let transaction = inner
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(failure)?;
        for (record, expected_version) in &pending.objects {
            replace(&transaction, record, *expected_version)?;
        }
        transaction.commit().map_err(failure)?;
        inner.pending = None;
        Ok(())
    }

    fn rollback_unit_of_work(&mut self, unit_of_work: &UnitOfWork) -> ObjectRuntimeResult<()> {
        self.rollback(unit_of_work).map_err(failure)
    }

    fn object_exists(&self, object_id: &ObjectId) -> ObjectRuntimeResult<bool> {
        let inner = self.lock().map_err(failure)?;
        Ok(stored_version(&inner.connection, object_id)
            .map_err(failure)?
            .is_some())
    }

    fn visit_objects(
        &self,
        visitor: &mut dyn FnMut(&ObjectRecord) -> ObjectRuntimeResult<()>,
    ) -> ObjectRuntimeResult<()> {
        let inner = self.lock().map_err(failure)?;
        // One record at a time, in identity order; the table is never held in memory.
        let mut statement = inner
            .connection
            .prepare("SELECT id FROM objects ORDER BY id")
            .map_err(failure)?;
        let mut ids = statement.query([]).map_err(failure)?;
        while let Some(row) = ids.next().map_err(failure)? {
            let id = ObjectId::new(row.get::<_, String>(0).map_err(failure)?);
            if let Some(record) = read(&inner.connection, &id).map_err(failure)? {
                visitor(&record)?;
            }
        }
        Ok(())
    }
}

impl SqliteStore {
    /// Opens the one Unit of Work a store can have at a time.
    pub(crate) fn begin(&self, unit_of_work: &UnitOfWork) -> Result<(), String> {
        let mut inner = self.lock()?;
        if let Some(open) = &inner.pending {
            return Err(format!(
                "a unit of work is already open: {}",
                open.unit_of_work
            ));
        }
        inner.pending = Some(PendingUnit {
            unit_of_work: unit_of_work.clone(),
            objects: Vec::new(),
            transactions: Vec::new(),
        });
        Ok(())
    }

    /// Forgets what was staged.
    pub(crate) fn rollback(&self, unit_of_work: &UnitOfWork) -> Result<(), String> {
        let mut inner = self.lock()?;
        match &inner.pending {
            Some(pending) if pending.unit_of_work == *unit_of_work => {
                inner.pending = None;
                Ok(())
            }
            _ => Err(format!("unit of work is not active: {unit_of_work}")),
        }
    }
}
