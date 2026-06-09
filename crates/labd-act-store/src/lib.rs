//! Append-only Act store boundary.
//!
//! Forbidden here: append_candidate, append_workorder, append_receipt, append_ghost.
//! Everything enters as a LogLine Act envelope and is stored as an Act.

use labd_core::{CanonicalBytes, StoredActHandle};

/// Opaque Act envelope. The concrete type must come from the real boundary layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLineActEnvelope {
    /// Canonical Act bytes. This is the byte authority for hashing.
    pub canonical_act_bytes: CanonicalBytes,
    /// Canonical envelope bytes.
    pub canonical_envelope_bytes: CanonicalBytes,
}

/// Store error placeholder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// The input was not an admissible Act envelope.
    InvalidEnvelope,
    /// The database rejected an append.
    AppendRejected,
}

/// Append-only Act store.
pub trait ActStore {
    /// Append one LogLine Act envelope.
    fn append(&self, envelope: LogLineActEnvelope) -> Result<StoredActHandle, StoreError>;

    /// Fetch by content hash.
    fn get(&self, content_hash: &str) -> Result<Option<StoredActHandle>, StoreError>;
}
