//! Bridge to the real Constitutional Runtime.
//!
//! This crate must not implement admission semantics locally.

use labd_act_store::LogLineActEnvelope;

/// Input to the Constitutional Runtime boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstitutionalInput {
    /// Source Act envelope.
    pub source_act: LogLineActEnvelope,
    /// Opaque operator context reference.
    pub operator_context_ref: String,
    /// Opaque boundary reference.
    pub boundary_ref: String,
    /// Opaque policy context reference.
    pub policy_context_ref: String,
    /// Opaque capability context reference.
    pub capability_context_ref: String,
}

/// Output categories from the Constitutional Runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConstitutionalOutput {
    /// Admit and emit Acts.
    Admit { emitted_acts: Vec<LogLineActEnvelope> },
    /// Reject and emit Acts.
    Reject { emitted_acts: Vec<LogLineActEnvelope> },
    /// Doubt and emit Acts.
    Doubt { emitted_acts: Vec<LogLineActEnvelope> },
    /// Needs authority and emits Acts preserving the requirement.
    NeedsAuthority { emitted_acts: Vec<LogLineActEnvelope> },
    /// Needs evidence and emits Acts preserving the requirement.
    NeedsEvidence { emitted_acts: Vec<LogLineActEnvelope> },
}

/// Constitutional bridge error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConstitutionalError {
    /// Runtime unavailable.
    Unavailable,
    /// Runtime returned an invalid boundary result.
    InvalidOutput,
}

/// Port for the real Constitutional Runtime.
pub trait ConstitutionalRuntimePort {
    /// Evaluate an input through the real Constitutional Runtime.
    fn evaluate(&self, input: ConstitutionalInput) -> Result<ConstitutionalOutput, ConstitutionalError>;
}
