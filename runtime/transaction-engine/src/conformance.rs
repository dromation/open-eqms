//! Transaction Store conformance suite for SPEC-003.
//!
//! A conforming Transaction Store passes both [`run_all`] (numbering, round trip,
//! duplicates, ordering, concurrency, determinism) and [`run_canonical_hash`] (the stored
//! record, hash included, equals the reference finalization over SPEC-003's Canonical
//! Transaction Content). They are separate entry points so that a provider with a known,
//! recorded hashing defect can still be checked for everything else.
//!
//! Unit-of-Work staging is not covered here: opening and committing a Unit of Work is
//! provider-owned (ADR-0002 point 4) and has no method on [`TransactionStore`]. Providers
//! test it through their own coordinator, or through the Process Engine's shared boundary.
//!
//! Compiled for this crate's own tests and, for other crates, behind the `conformance`
//! feature. It is test code: a failing check panics with the name of the case.

use crate::crypto::CryptographicProvider;
use crate::errors::TransactionEngineError;
use crate::storage::{
    finalize_prepared_transaction, PreparedTransaction, TransactionIdGenerator, TransactionStore,
};
use crate::types::*;
use crate::{AppendTransactionRequest, AppendTransactionResult, TransactionEngine};
use std::collections::BTreeMap;
use std::sync::{Arc, Barrier};
use std::thread;

/// Names of the cases run by [`run_all`], in order.
pub const CASES: [&str; 7] = [
    "every_level_round_trips_exactly",
    "numbering_is_contiguous_and_sequence_is_level_2_only",
    "range_reads_continue_incrementally",
    "duplicate_identity_is_rejected_and_log_unchanged",
    "missing_transactions_are_distinct_errors",
    "concurrent_appends_receive_distinct_numbering",
    "same_calls_produce_the_same_log",
];

/// Names of the cases run by [`run_canonical_hash`], in order.
pub const CANONICAL_HASH_CASES: [&str; 1] = ["stored_records_equal_the_reference_finalization"];

/// Runs every core case against fresh stores made by `make`. Panics on the first failure,
/// naming the case.
pub fn run_all<S, F>(make: F)
where
    S: TransactionStore + Send + 'static,
    F: Fn() -> S,
{
    every_level_round_trips_exactly(make());
    numbering_is_contiguous_and_sequence_is_level_2_only(make());
    range_reads_continue_incrementally(make());
    duplicate_identity_is_rejected_and_log_unchanged(make());
    missing_transactions_are_distinct_errors(make());
    concurrent_appends_receive_distinct_numbering(make());
    same_calls_produce_the_same_log(make(), make());
}

/// Checks that the store hashes SPEC-003 Canonical Transaction Content: every stored
/// record must equal what the reference finalization produces for the same prepared
/// Transaction, numbering and Cryptographic Provider.
pub fn run_canonical_hash<S, F>(make: F)
where
    S: TransactionStore,
    F: Fn() -> S,
{
    stored_records_equal_the_reference_finalization(make());
}

/// Transaction identities handed out in a fixed order, then `conformance-txn-<n>`.
pub struct ScriptedTransactionIds {
    ids: Vec<TransactionId>,
    index: usize,
}

impl ScriptedTransactionIds {
    /// Creates a generator that returns `ids` first.
    pub fn new(ids: &[&str]) -> Self {
        Self {
            ids: ids.iter().map(|id| TransactionId::new(*id)).collect(),
            index: 0,
        }
    }
}

impl TransactionIdGenerator for ScriptedTransactionIds {
    fn next_id(&mut self) -> TransactionId {
        let id =
            self.ids.get(self.index).cloned().unwrap_or_else(|| {
                TransactionId::new(format!("conformance-txn-{}", self.index + 1))
            });
        self.index += 1;
        id
    }
}

/// Deterministic, test-only Cryptographic Provider: FNV-1a for hashing, and a signature
/// that verifies when it equals `signature:<revision>:<signer>`. Not a real algorithm.
#[derive(Clone, Copy, Debug, Default)]
pub struct ConformanceCrypto;

impl CryptographicProvider for ConformanceCrypto {
    fn hash(&mut self, canonical_content: &[u8]) -> Result<TransactionHash, String> {
        let mut hash = 0xcbf29ce484222325_u64;
        for byte in canonical_content {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        Ok(TransactionHash::new(format!(
            "conformance-{hash:016x}-{}",
            canonical_content.len()
        )))
    }

    fn verify(
        &mut self,
        signed_revision: &SignedRevision,
        signer: &SignerRef,
        signature: &CryptographicSignature,
    ) -> Result<bool, String> {
        Ok(signature.as_str() == signature_token(signed_revision.version(), signer))
    }
}

fn signature_token(version: Version, signer: &SignerRef) -> String {
    format!("signature:{}:{}", version.value(), signer.as_str())
}

type Engine<S> = TransactionEngine<S, ScriptedTransactionIds, ConformanceCrypto>;

fn engine<S: TransactionStore>(store: S, ids: &[&str]) -> Engine<S> {
    TransactionEngine::new(store, ScriptedTransactionIds::new(ids), ConformanceCrypto)
}

fn timestamp(value: &str) -> TransactionTimestamp {
    TransactionTimestamp::new(value)
}

fn request(level: TransactionLevel, object: &str) -> AppendTransactionRequest {
    let resulting_version = Version::new(2);
    let mut request = AppendTransactionRequest {
        schema_version: TransactionSchemaVersion::new(1),
        level,
        object_id: ObjectId::new(object),
        operation: OperationDescriptor::new("conformance.update"),
        old_value: PropertyValue::Text {
            value: "old — ščž".to_owned(),
            language: Some("sl".to_owned()),
        },
        new_value: PropertyValue::Number(0.1 + 0.2),
        actor: ActorRef::new("actor-1"),
        device: DeviceRef::new("device-1"),
        site: None,
        edit_timestamp: timestamp("2026-07-15T10:00:00Z"),
        base_version: Version::initial(),
        resulting_version,
        server_receipt_time: level
            .requires_level2_fields()
            .then(|| timestamp("2026-07-15T10:00:01Z")),
        prior_reference: None,
        prior_transaction_hash: None,
        rule_evaluation: None,
        signer: None,
        signer_role: None,
        signature_meaning: None,
        authentication_evidence: None,
        signed_revision: None,
        reason: None,
        signing_timestamp: None,
        signature: None,
    };
    if level.requires_level3_fields() {
        let signer = SignerRef::new("signer-1");
        request.signer = Some(signer.clone());
        request.signer_role = Some(SignerRole::new("qa-approver"));
        request.signature_meaning = Some(SignatureMeaning::new("approved"));
        request.authentication_evidence = Some(AuthenticationEvidenceRef::new("auth-1"));
        request.signed_revision = Some(SignedRevision::new(resulting_version));
        request.reason = Some(Reason::new("release"));
        request.signing_timestamp = Some(timestamp("2026-07-15T10:00:02Z"));
        request.signature = Some(CryptographicSignature::new(signature_token(
            resulting_version,
            &signer,
        )));
    }
    request
}

/// A Level 2 request with every optional field set.
fn full_level2(prior: &TransactionId) -> AppendTransactionRequest {
    let mut request = request(TransactionLevel::Level2, "object-2");
    request.site = Some(SiteRef::new("site-1"));
    request.prior_reference = Some(PriorReference::Transaction(prior.clone()));
    request.prior_transaction_hash = Some(PriorTransactionHash::new("prior-hash"));
    request.rule_evaluation = Some(RuleEvaluationMetadata {
        triggering_event_ref: Some("event-1".to_owned()),
        rule_version: Some("rule@1".to_owned()),
        evaluation_result: Some("passed".to_owned()),
        generated_actions: vec!["b-action".to_owned(), "a-action".to_owned()],
        execution_metadata: BTreeMap::from([
            ("duration_ms".to_owned(), "4".to_owned()),
            ("engine".to_owned(), "conformance".to_owned()),
        ]),
    });
    request
}

fn committed(result: AppendTransactionResult, case: &str) -> TransactionRecord {
    match result {
        AppendTransactionResult::Committed(committed) => committed.record,
        AppendTransactionResult::Staged(_) => panic!("{case}: expected an independent commit"),
    }
}

fn whole_log<S: TransactionStore>(engine: &Engine<S>) -> Vec<TransactionRecord> {
    engine
        .read_append_index_range(AppendIndex::first(), 10_000)
        .expect("conformance: reading the whole log")
        .transactions
}

fn every_level_round_trips_exactly<S: TransactionStore>(store: S) {
    let case = "every_level_round_trips_exactly";
    let engine = engine(store, &["t-1", "t-2", "t-3"]);
    let level1 = committed(
        engine
            .append_transaction(request(TransactionLevel::Level1, "object-1"))
            .expect(case),
        case,
    );
    let level2 = committed(
        engine
            .append_transaction(full_level2(&level1.id))
            .expect(case),
        case,
    );
    let level3 = committed(
        engine
            .append_transaction(request(TransactionLevel::Level3, "object-3"))
            .expect(case),
        case,
    );

    for record in [&level1, &level2, &level3] {
        assert_eq!(
            engine.read_transaction(&record.id).expect(case),
            *record,
            "{case}"
        );
    }
    assert_eq!(
        whole_log(&engine),
        vec![level1, level2, level3],
        "{case}: range read"
    );
}

fn numbering_is_contiguous_and_sequence_is_level_2_only<S: TransactionStore>(store: S) {
    let case = "numbering_is_contiguous_and_sequence_is_level_2_only";
    let engine = engine(store, &[]);
    for (level, object) in [
        (TransactionLevel::Level1, "o-1"),
        (TransactionLevel::Level2, "o-2"),
        (TransactionLevel::Level1, "o-3"),
        (TransactionLevel::Level3, "o-4"),
    ] {
        engine
            .append_transaction(request(level, object))
            .expect(case);
    }
    let log = whole_log(&engine);

    assert_eq!(
        log.iter()
            .map(|record| record.append_index.value())
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4],
        "{case}: Append Index for every level"
    );
    assert_eq!(
        log.iter()
            .map(|record| record.transaction_sequence.map(|sequence| sequence.value()))
            .collect::<Vec<_>>(),
        vec![None, Some(1), None, Some(2)],
        "{case}: Transaction Sequence for Level 2+ only"
    );
    assert_eq!(
        log.iter()
            .map(|record| record.transaction_hash.is_some())
            .collect::<Vec<_>>(),
        vec![false, true, false, true],
        "{case}: hash for Level 2+ only"
    );
}

fn range_reads_continue_incrementally<S: TransactionStore>(store: S) {
    let case = "range_reads_continue_incrementally";
    let engine = engine(store, &[]);
    for object in ["o-1", "o-2", "o-3"] {
        engine
            .append_transaction(request(TransactionLevel::Level1, object))
            .expect(case);
    }

    let first = engine
        .read_append_index_range(AppendIndex::first(), 2)
        .expect(case);
    assert_eq!(first.transactions.len(), 2, "{case}: first batch");
    let second = engine
        .read_append_index_range(first.next_start.expect(case), 2)
        .expect(case);
    assert_eq!(second.transactions.len(), 1, "{case}: second batch");
    assert_eq!(
        second.transactions[0].append_index,
        AppendIndex::new(3),
        "{case}"
    );
    let past_end = engine
        .read_append_index_range(second.next_start.expect(case), 2)
        .expect(case);
    assert!(
        past_end.transactions.is_empty(),
        "{case}: nothing past the end"
    );
    assert_eq!(past_end.next_start, None, "{case}");
}

fn duplicate_identity_is_rejected_and_log_unchanged<S: TransactionStore>(store: S) {
    let case = "duplicate_identity_is_rejected_and_log_unchanged";
    let engine = engine(store, &["same", "same"]);
    let first = committed(
        engine
            .append_transaction(request(TransactionLevel::Level2, "o-1"))
            .expect(case),
        case,
    );

    assert!(
        matches!(
            engine.append_transaction(request(TransactionLevel::Level2, "o-2")),
            Err(TransactionEngineError::DuplicateIdentity { .. })
        ),
        "{case}"
    );
    assert_eq!(
        whole_log(&engine),
        vec![first],
        "{case}: no numbering used up"
    );
    let next = committed(
        engine
            .append_transaction(request(TransactionLevel::Level2, "o-3"))
            .expect(case),
        case,
    );
    assert_eq!(
        next.append_index,
        AppendIndex::new(2),
        "{case}: next Append Index"
    );
    assert_eq!(
        next.transaction_sequence,
        Some(TransactionSequence::new(2)),
        "{case}: next Transaction Sequence"
    );
}

fn missing_transactions_are_distinct_errors<S: TransactionStore>(store: S) {
    let case = "missing_transactions_are_distinct_errors";
    let engine = engine(store, &[]);

    assert!(
        matches!(
            engine.read_transaction(&TransactionId::new("missing")),
            Err(TransactionEngineError::TransactionNotFound { .. })
        ),
        "{case}"
    );
    let range = engine
        .read_append_index_range(AppendIndex::first(), 10)
        .expect(case);
    assert!(
        range.transactions.is_empty() && range.next_start.is_none(),
        "{case}"
    );
}

fn concurrent_appends_receive_distinct_numbering<S>(store: S)
where
    S: TransactionStore + Send + 'static,
{
    let case = "concurrent_appends_receive_distinct_numbering";
    let engine = engine(store, &["t-1", "t-2"]);
    let barrier = Arc::new(Barrier::new(2));
    let handles = ["o-1", "o-2"].map(|object| {
        let engine = engine.clone();
        let barrier = Arc::clone(&barrier);
        thread::spawn(move || {
            barrier.wait();
            engine.append_transaction(request(TransactionLevel::Level2, object))
        })
    });
    for handle in handles {
        handle.join().expect(case).expect(case);
    }
    let log = whole_log(&engine);

    assert_eq!(
        log.iter()
            .map(|record| (
                record.append_index.value(),
                record.transaction_sequence.map(|sequence| sequence.value())
            ))
            .collect::<Vec<_>>(),
        vec![(1, Some(1)), (2, Some(2))],
        "{case}"
    );
}

fn same_calls_produce_the_same_log<S: TransactionStore>(first: S, second: S) {
    let case = "same_calls_produce_the_same_log";
    let run = |store: S| {
        let engine = engine(store, &[]);
        let level1 = committed(
            engine
                .append_transaction(request(TransactionLevel::Level1, "o-1"))
                .expect(case),
            case,
        );
        engine
            .append_transaction(full_level2(&level1.id))
            .expect(case);
        whole_log(&engine)
    };

    assert_eq!(run(first), run(second), "{case}");
}

fn stored_records_equal_the_reference_finalization<S: TransactionStore>(store: S) {
    let case = "stored_records_equal_the_reference_finalization";
    let engine = engine(store, &["t-1", "t-2", "t-3"]);
    let requests = [
        request(TransactionLevel::Level1, "o-1"),
        full_level2(&TransactionId::new("t-1")),
        request(TransactionLevel::Level3, "o-3"),
    ];
    let mut sequence = 0;
    for (index, request) in requests.into_iter().enumerate() {
        let stored = committed(
            engine.append_transaction(request.clone()).expect(case),
            case,
        );
        let level2 = request.level.requires_level2_fields();
        if level2 {
            sequence += 1;
        }
        let expected = finalize_prepared_transaction(
            PreparedTransaction::from_request(stored.id.clone(), request),
            AppendIndex::new(index as u64 + 1),
            level2.then(|| TransactionSequence::new(sequence)),
            &mut ConformanceCrypto,
        )
        .expect(case);

        assert_eq!(
            stored, expected,
            "{case}: {} must be hashed over SPEC-003 Canonical Transaction Content",
            stored.id
        );
    }
}
