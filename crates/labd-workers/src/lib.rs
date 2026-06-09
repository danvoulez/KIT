//! Worker boundary.
//!
//! Workers execute bounded work and return evidence/report observations.
//! They must never close receipts.

use labd_dispatch::ProjectedWork;

/// Worker observation returned after bounded execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerObservation {
    /// Source work content hash.
    pub work_hash: String,
    /// Opaque report blob or Act reference.
    pub report_ref: String,
}

/// Worker error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkerError {
    /// Capability was not allowed by the requested_execution Act.
    CapabilityDenied,
    /// Execution failed.
    ExecutionFailed,
}

/// Worker contract.
pub trait Worker {
    /// Worker kind.
    fn kind(&self) -> &'static str;

    /// Execute bounded work and return an observation. No receipt closure here.
    fn execute(&self, work: ProjectedWork) -> Result<WorkerObservation, WorkerError>;
}
