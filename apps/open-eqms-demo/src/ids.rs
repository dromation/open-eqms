use open_eqms_event_engine::storage::{AppendSequenceGenerator, EventIdGenerator};
use open_eqms_event_engine::types::{AppendSequence, EventId};
use open_eqms_object_runtime::storage::ObjectIdGenerator;
use open_eqms_runtime_contracts::ObjectId;
use open_eqms_transaction_engine::storage::TransactionIdGenerator;
use open_eqms_transaction_engine::types::TransactionId;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// The order in which identities were handed out. The number at the end is padded to four
/// digits only, so as text `q-10000` would come before `q-9999`.
pub fn in_order(left: &str, right: &str) -> std::cmp::Ordering {
    fn key(id: &str) -> (&str, usize, &str) {
        match id.rsplit_once('-') {
            Some((prefix, number))
                if !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()) =>
            {
                let number = number.trim_start_matches('0');
                (prefix, number.len(), number)
            }
            _ => (id, 0, ""),
        }
    }
    key(left).cmp(&key(right)).then_with(|| left.cmp(right))
}

#[derive(Clone, Debug)]
pub struct DeterministicObjectIds {
    prefix: String,
    next: u64,
}

impl DeterministicObjectIds {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
            next: 1,
        }
    }

    pub fn with_start(prefix: impl Into<String>, next: u64) -> Self {
        Self {
            prefix: prefix.into(),
            next,
        }
    }
}

impl ObjectIdGenerator for DeterministicObjectIds {
    fn next_id(&mut self) -> ObjectId {
        let id = ObjectId::new(format!("{}-{:04}", self.prefix, self.next));
        self.next += 1;
        id
    }
}

/// Event identity source. Clones share one counter so that two engines built
/// over the same store (the demo's Event Engine and the Process Engine's own
/// Event Engine) can never allocate the same identity.
#[derive(Clone, Debug)]
pub struct DeterministicEventIds {
    prefix: String,
    next: Arc<AtomicU64>,
}

impl DeterministicEventIds {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self::with_start(prefix, 1)
    }

    pub fn with_start(prefix: impl Into<String>, next: u64) -> Self {
        Self {
            prefix: prefix.into(),
            next: Arc::new(AtomicU64::new(next)),
        }
    }
}

impl EventIdGenerator for DeterministicEventIds {
    fn next_id(&mut self) -> EventId {
        let next = self.next.fetch_add(1, Ordering::SeqCst);
        EventId::new(format!("{}-{:04}", self.prefix, next))
    }
}

/// Transaction identity source. Clones share one counter (see `DeterministicEventIds`).
#[derive(Clone, Debug)]
pub struct DeterministicTransactionIds {
    prefix: String,
    next: Arc<AtomicU64>,
}

impl DeterministicTransactionIds {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self::with_start(prefix, 1)
    }

    pub fn with_start(prefix: impl Into<String>, next: u64) -> Self {
        Self {
            prefix: prefix.into(),
            next: Arc::new(AtomicU64::new(next)),
        }
    }
}

impl TransactionIdGenerator for DeterministicTransactionIds {
    fn next_id(&mut self) -> TransactionId {
        let next = self.next.fetch_add(1, Ordering::SeqCst);
        TransactionId::new(format!("{}-{:04}", self.prefix, next))
    }
}

/// Event append-sequence source. Clones share one counter (see `DeterministicEventIds`).
#[derive(Clone, Debug)]
pub struct DeterministicAppendSequences {
    next: Arc<AtomicU64>,
}

impl DeterministicAppendSequences {
    pub fn new() -> Self {
        Self::with_start(1)
    }

    pub fn with_start(next: u64) -> Self {
        Self {
            next: Arc::new(AtomicU64::new(next)),
        }
    }
}

impl Default for DeterministicAppendSequences {
    fn default() -> Self {
        Self::new()
    }
}

impl AppendSequenceGenerator for DeterministicAppendSequences {
    fn next_sequence(&mut self) -> AppendSequence {
        AppendSequence::new(self.next.fetch_add(1, Ordering::SeqCst))
    }
}
