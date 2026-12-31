//! The Transaction Engine's store and the shared transition boundary over the transaction
//! tables. Numbering and the hash happen inside the SQLite transaction that stores the
//! record; records are only ever inserted.

use crate::values::{self, columns, value_at};
use crate::{objects, SqliteStore, StoreError};
use open_eqms_process_engine::{ProcessEngineError, ProcessEngineResult, SharedTransitionStore};
use open_eqms_runtime_contracts::UnitOfWork;
use open_eqms_transaction_engine::crypto::CryptographicProvider;
use open_eqms_transaction_engine::errors::{TransactionEngineError, TransactionEngineResult};
use open_eqms_transaction_engine::storage::{
    finalize_prepared_transaction, PreparedTransaction, TransactionStore,
};
use open_eqms_transaction_engine::types::{
    ActorRef, AppendIndex, AuthenticationEvidenceRef, CryptographicSignature, DeviceRef, ObjectId,
    OperationDescriptor, PriorReference, PriorTransactionHash, Reason, RuleEvaluationMetadata,
    SignatureMeaning, SignedRevision, SignerRef, SignerRole, SiteRef, TransactionHash,
    TransactionId, TransactionLevel, TransactionRecord, TransactionSchemaVersion,
    TransactionSequence, TransactionTimestamp, Version,
};
use rusqlite::{
    params_from_iter, types::Value, Connection, OptionalExtension, Row, TransactionBehavior,
};
use std::collections::BTreeMap;

/// The columns of a stored Transaction, in the order they are written and read.
const COLUMNS: [&str; 39] = [
    "append_index",
    "id",
    "schema_version",
    "level",
    "object_id",
    "operation",
    "old_kind",
    "old_text",
    "old_number",
    "old_boolean",
    "old_language",
    "old_blob",
    "new_kind",
    "new_text",
    "new_number",
    "new_boolean",
    "new_language",
    "new_blob",
    "actor",
    "device",
    "site",
    "edit_timestamp",
    "base_version",
    "resulting_version",
    "transaction_sequence",
    "server_receipt_time",
    "prior_reference_kind",
    "prior_reference",
    "prior_transaction_hash",
    "transaction_hash",
    "rule_evaluated",
    "rule_event",
    "rule_version",
    "rule_result",
    "signer",
    "signer_role",
    "signature_meaning",
    "authentication_evidence",
    "signed_revision",
];

/// The rest of the columns: what a signature adds.
const SIGNING_COLUMNS: [&str; 3] = ["reason", "signing_timestamp", "signature"];

fn column_list() -> String {
    let mut all = COLUMNS.to_vec();
    all.extend(SIGNING_COLUMNS);
    all.join(", ")
}

fn failure(message: impl ToString) -> TransactionEngineError {
    TransactionEngineError::StorageProviderFailure {
        message: message.to_string(),
    }
}

fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

fn maybe(value: Option<&str>) -> Value {
    value.map_or(Value::Null, text)
}

fn level_from(name: &str) -> rusqlite::Result<TransactionLevel> {
    [
        TransactionLevel::Level1,
        TransactionLevel::Level2,
        TransactionLevel::Level3,
        TransactionLevel::Unsupported,
    ]
    .into_iter()
    .find(|level| level.as_str() == name)
    .ok_or_else(|| values::unreadable(3, format!("unknown transaction level: {name}")))
}

pub(crate) fn insert(connection: &Connection, record: &TransactionRecord) -> rusqlite::Result<()> {
    let index = values::signed(record.append_index.value())?;
    let mut row = vec![
        Value::Integer(index),
        text(record.id.as_str()),
        Value::Integer(i64::from(record.schema_version.value())),
        text(record.level.as_str()),
        text(record.object_id.as_str()),
        text(record.operation.as_str()),
    ];
    for value in [&record.old_value, &record.new_value] {
        let (kind, words, number, boolean, language, blob) = columns(value);
        row.extend([
            text(kind),
            maybe(words),
            number.map_or(Value::Null, Value::Real),
            boolean.map_or(Value::Null, |boolean| Value::Integer(i64::from(boolean))),
            maybe(language),
            blob.map_or(Value::Null, |blob| Value::Blob(blob.to_vec())),
        ]);
    }
    let (reference_kind, reference) = match &record.prior_reference {
        Some(PriorReference::Transaction(id)) => (Some("transaction"), Some(id.as_str())),
        Some(PriorReference::Event(id)) => (Some("event"), Some(id.as_str())),
        None => (None, None),
    };
    let rule = record.rule_evaluation.as_ref();
    row.extend([
        text(record.actor.as_str()),
        text(record.device.as_str()),
        maybe(record.site.as_ref().map(SiteRef::as_str)),
        text(record.edit_timestamp.as_str()),
        Value::Integer(values::signed(record.base_version.value())?),
        Value::Integer(values::signed(record.resulting_version.value())?),
        match record.transaction_sequence {
            Some(sequence) => Value::Integer(values::signed(sequence.value())?),
            None => Value::Null,
        },
        maybe(
            record
                .server_receipt_time
                .as_ref()
                .map(TransactionTimestamp::as_str),
        ),
        maybe(reference_kind),
        maybe(reference),
        maybe(
            record
                .prior_transaction_hash
                .as_ref()
                .map(PriorTransactionHash::as_str),
        ),
        maybe(
            record
                .transaction_hash
                .as_ref()
                .map(TransactionHash::as_str),
        ),
        Value::Integer(i64::from(rule.is_some())),
        maybe(rule.and_then(|rule| rule.triggering_event_ref.as_deref())),
        maybe(rule.and_then(|rule| rule.rule_version.as_deref())),
        maybe(rule.and_then(|rule| rule.evaluation_result.as_deref())),
        maybe(record.signer.as_ref().map(SignerRef::as_str)),
        maybe(record.signer_role.as_ref().map(SignerRole::as_str)),
        maybe(
            record
                .signature_meaning
                .as_ref()
                .map(SignatureMeaning::as_str),
        ),
        maybe(
            record
                .authentication_evidence
                .as_ref()
                .map(AuthenticationEvidenceRef::as_str),
        ),
        match record.signed_revision {
            Some(revision) => Value::Integer(values::signed(revision.version().value())?),
            None => Value::Null,
        },
        maybe(record.reason.as_ref().map(Reason::as_str)),
        maybe(
            record
                .signing_timestamp
                .as_ref()
                .map(TransactionTimestamp::as_str),
        ),
        maybe(
            record
                .signature
                .as_ref()
                .map(CryptographicSignature::as_str),
        ),
    ]);
    let marks = vec!["?"; row.len()].join(", ");
    connection
        .prepare_cached(&format!(
            "INSERT INTO transactions ({}) VALUES ({marks})",
            column_list()
        ))?
        .execute(params_from_iter(row))?;
    if let Some(rule) = rule {
        let mut statement =
            connection.prepare_cached("INSERT INTO transaction_actions VALUES (?1, ?2, ?3)")?;
        for (position, action) in rule.generated_actions.iter().enumerate() {
            statement.execute(rusqlite::params![
                index,
                values::signed(position as u64)?,
                action
            ])?;
        }
        let mut statement =
            connection.prepare_cached("INSERT INTO transaction_metadata VALUES (?1, ?2, ?3)")?;
        for (name, value) in &rule.execution_metadata {
            statement.execute(rusqlite::params![index, name, value])?;
        }
    }
    Ok(())
}

fn number<T: TryFrom<i64>>(row: &Row<'_>, column: usize) -> rusqlite::Result<Option<T>> {
    let found: Option<i64> = row.get(column)?;
    found
        .map(|found| {
            T::try_from(found)
                .map_err(|_| values::unreadable(column, format!("number out of range: {found}")))
        })
        .transpose()
}

fn record_of(connection: &Connection, row: &Row<'_>) -> rusqlite::Result<TransactionRecord> {
    let words = |column: usize| -> rusqlite::Result<String> { row.get(column) };
    let perhaps = |column: usize| -> rusqlite::Result<Option<String>> { row.get(column) };
    let index: i64 = row.get(0)?;
    let prior_reference = match (perhaps(26)?.as_deref(), perhaps(27)?) {
        (Some("transaction"), Some(id)) => {
            Some(PriorReference::Transaction(TransactionId::new(id)))
        }
        (Some("event"), Some(id)) => Some(PriorReference::Event(id)),
        (None, None) => None,
        _ => return Err(values::unreadable(26, "unknown prior reference")),
    };
    let rule_evaluation = if row.get::<_, bool>(30)? {
        let generated_actions = connection
            .prepare_cached(
                "SELECT action FROM transaction_actions WHERE append_index = ?1
                 ORDER BY position",
            )?
            .query_map([index], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<String>>>()?;
        let execution_metadata = connection
            .prepare_cached(
                "SELECT name, value FROM transaction_metadata WHERE append_index = ?1
                 ORDER BY name",
            )?
            .query_map([index], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<BTreeMap<String, String>>>()?;
        Some(RuleEvaluationMetadata {
            triggering_event_ref: perhaps(31)?,
            rule_version: perhaps(32)?,
            evaluation_result: perhaps(33)?,
            generated_actions,
            execution_metadata,
        })
    } else {
        None
    };
    Ok(TransactionRecord::new(
        TransactionId::new(words(1)?),
        TransactionSchemaVersion::new(values::unsigned(row, 2)?),
        level_from(&words(3)?)?,
        ObjectId::new(words(4)?),
        OperationDescriptor::new(words(5)?),
        value_at(row, 6)?,
        value_at(row, 12)?,
        ActorRef::new(words(18)?),
        DeviceRef::new(words(19)?),
        perhaps(20)?.map(SiteRef::new),
        TransactionTimestamp::new(words(21)?),
        Version::new(values::unsigned(row, 22)?),
        Version::new(values::unsigned(row, 23)?),
        AppendIndex::new(values::unsigned(row, 0)?),
        number(row, 24)?.map(TransactionSequence::new),
        perhaps(25)?.map(TransactionTimestamp::new),
        prior_reference,
        perhaps(28)?.map(PriorTransactionHash::new),
        perhaps(29)?.map(TransactionHash::new),
        rule_evaluation,
        perhaps(34)?.map(SignerRef::new),
        perhaps(35)?.map(SignerRole::new),
        perhaps(36)?.map(SignatureMeaning::new),
        perhaps(37)?.map(AuthenticationEvidenceRef::new),
        number(row, 38)?.map(|version| SignedRevision::new(Version::new(version))),
        perhaps(39)?.map(Reason::new),
        perhaps(40)?.map(TransactionTimestamp::new),
        perhaps(41)?.map(CryptographicSignature::new),
    ))
}

fn committed(connection: &Connection, id: &TransactionId) -> rusqlite::Result<bool> {
    connection
        .prepare_cached("SELECT 1 FROM transactions WHERE id = ?1")?
        .query_row([id.as_str()], |_| Ok(()))
        .optional()
        .map(|found| found.is_some())
}

fn highest(connection: &Connection, column: &str) -> rusqlite::Result<u64> {
    connection
        .prepare_cached(&format!(
            "SELECT COALESCE(MAX({column}), 0) FROM transactions"
        ))?
        .query_row([], |row| values::unsigned(row, 0))
}

/// Gives a prepared Transaction its numbers and hash and writes it. The caller holds the
/// SQLite transaction, so that the numbers and the record are stored together or not.
fn append<C: CryptographicProvider>(
    connection: &Connection,
    prepared: PreparedTransaction,
    cryptographic_provider: &mut C,
) -> TransactionEngineResult<TransactionRecord> {
    if committed(connection, &prepared.id).map_err(failure)? {
        return Err(TransactionEngineError::DuplicateIdentity {
            transaction_id: prepared.id,
        });
    }
    let index = AppendIndex::new(highest(connection, "append_index").map_err(failure)? + 1);
    let sequence = if prepared.level.requires_level2_fields() {
        let last = highest(connection, "transaction_sequence").map_err(failure)?;
        Some(TransactionSequence::new(last + 1))
    } else {
        None
    };
    let record = finalize_prepared_transaction(prepared, index, sequence, cryptographic_provider)?;
    insert(connection, &record).map_err(failure)?;
    Ok(record)
}

impl SqliteStore {
    /// The highest Append Index stored, so that a caller can go on after a restart. Zero
    /// when there is no Transaction.
    pub fn highest_append_index(&self) -> Result<u64, StoreError> {
        let inner = self.lock().map_err(StoreError::Sqlite)?;
        Ok(highest(&inner.connection, "append_index")?)
    }

    fn commit_both<C: CryptographicProvider>(
        &self,
        unit_of_work: &UnitOfWork,
        cryptographic_provider: &mut C,
    ) -> Result<(), String> {
        let mut inner = self.lock()?;
        let inner = &mut *inner;
        let pending = match &inner.pending {
            Some(pending) if pending.unit_of_work == *unit_of_work => pending,
            _ => return Err(format!("unit of work is not active: {unit_of_work}")),
        };
        // State and audit in one SQLite transaction (ADR-0002); a failure drops it, which
        // rolls back, and leaves the unit open for the caller to give up.
        let transaction = inner
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| error.to_string())?;
        for (record, expected_version) in &pending.objects {
            objects::replace(&transaction, record, *expected_version)
                .map_err(|error| error.to_string())?;
        }
        for prepared in &pending.transactions {
            append(&transaction, prepared.clone(), cryptographic_provider)
                .map_err(|error| error.to_string())?;
        }
        transaction.commit().map_err(|error| error.to_string())?;
        inner.pending = None;
        Ok(())
    }
}

impl TransactionStore for SqliteStore {
    fn transaction_exists(&self, transaction_id: &TransactionId) -> TransactionEngineResult<bool> {
        let inner = self.lock().map_err(failure)?;
        Ok(inner.is_staged(transaction_id)
            || committed(&inner.connection, transaction_id).map_err(failure)?)
    }

    fn get_transaction(
        &self,
        transaction_id: &TransactionId,
    ) -> TransactionEngineResult<Option<TransactionRecord>> {
        let inner = self.lock().map_err(failure)?;
        let connection = &inner.connection;
        let found = connection
            .prepare_cached(&format!(
                "SELECT {} FROM transactions WHERE id = ?1",
                column_list()
            ))
            .map_err(failure)?
            .query_row([transaction_id.as_str()], |row| record_of(connection, row))
            .optional()
            .map_err(failure);
        found
    }

    fn append_transaction<C: CryptographicProvider>(
        &mut self,
        prepared: PreparedTransaction,
        cryptographic_provider: &mut C,
    ) -> TransactionEngineResult<TransactionRecord> {
        let mut inner = self.lock().map_err(failure)?;
        if inner.is_staged(&prepared.id) {
            return Err(TransactionEngineError::DuplicateIdentity {
                transaction_id: prepared.id,
            });
        }
        let transaction = inner
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(failure)?;
        let record = append(&transaction, prepared, cryptographic_provider)?;
        transaction.commit().map_err(failure)?;
        Ok(record)
    }

    fn stage_transaction(
        &mut self,
        unit_of_work: &UnitOfWork,
        prepared: PreparedTransaction,
    ) -> TransactionEngineResult<()> {
        let mut inner = self.lock().map_err(failure)?;
        if inner.is_staged(&prepared.id)
            || committed(&inner.connection, &prepared.id).map_err(failure)?
        {
            return Err(TransactionEngineError::DuplicateIdentity {
                transaction_id: prepared.id,
            });
        }
        match &mut inner.pending {
            Some(pending) if pending.unit_of_work == *unit_of_work => {
                pending.transactions.push(prepared);
                Ok(())
            }
            _ => Err(failure(format!(
                "unit of work is not active: {unit_of_work}"
            ))),
        }
    }

    fn read_append_index_range(
        &self,
        start: AppendIndex,
        max: usize,
    ) -> TransactionEngineResult<Vec<TransactionRecord>> {
        let inner = self.lock().map_err(failure)?;
        let Ok(start) = i64::try_from(start.value()) else {
            return Ok(Vec::new());
        };
        let max = i64::try_from(max).unwrap_or(i64::MAX);
        let connection = &inner.connection;
        let found = connection
            .prepare_cached(&format!(
                "SELECT {} FROM transactions WHERE append_index >= ?1
                 ORDER BY append_index LIMIT ?2",
                column_list()
            ))
            .map_err(failure)?
            .query_map([start, max], |row| record_of(connection, row))
            .map_err(failure)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(failure);
        found
    }
}

impl SharedTransitionStore for SqliteStore {
    fn begin_shared_transition(&self, unit_of_work: &UnitOfWork) -> ProcessEngineResult<()> {
        self.begin(unit_of_work)
            .map_err(|message| ProcessEngineError::UnitOfWorkBeginFailure { message })
    }

    fn commit_shared_transition<C>(
        &self,
        unit_of_work: &UnitOfWork,
        cryptographic_provider: &mut C,
    ) -> ProcessEngineResult<()>
    where
        C: CryptographicProvider,
    {
        self.commit_both(unit_of_work, cryptographic_provider)
            .map_err(|message| ProcessEngineError::UnitOfWorkCommitFailure { message })
    }

    fn rollback_shared_transition(&self, unit_of_work: &UnitOfWork) -> ProcessEngineResult<()> {
        self.rollback(unit_of_work)
            .map_err(|message| ProcessEngineError::UnitOfWorkFailure { message })
    }
}
