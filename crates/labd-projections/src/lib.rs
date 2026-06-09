//! Projection discipline.
//!
//! A projection is rebuildable from `logline_acts`. If it cannot be rebuilt,
//! it has become hidden truth and must be rejected.

use labd_core::StoredActHandle;

/// Projection update placeholder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectionUpdate {
    /// Projection name.
    pub projection: &'static str,
    /// Source Act content hash.
    pub source_content_hash: String,
}

/// Projection contract.
pub trait Projection {
    /// Projection name.
    fn name(&self) -> &'static str;

    /// Apply one stored Act to produce operational updates.
    fn apply(&self, act: &StoredActHandle) -> Vec<ProjectionUpdate>;
}

/// Names of initial projections.
pub const INITIAL_PROJECTIONS: [&str; 10] = [
    "projection_timeline",
    "projection_today",
    "projection_due",
    "projection_queue",
    "projection_receipts",
    "projection_ghosts",
    "projection_registry",
    "projection_machines",
    "projection_workflows",
    "projection_policies",
];
