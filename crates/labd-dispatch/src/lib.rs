//! Dispatch projection boundary.
//!
//! Dispatch materializes work from Acts. It does not create semantic truth.

/// Projected work item derived from a requested_execution Act.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedWork {
    /// Source Act content hash.
    pub content_hash: String,
    /// Queue name.
    pub queue_name: String,
    /// Worker kind.
    pub worker_kind: String,
}

/// Claim record. This is operational only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueClaim {
    /// Work content hash.
    pub content_hash: String,
    /// Claimed by worker id.
    pub claimed_by: String,
}
