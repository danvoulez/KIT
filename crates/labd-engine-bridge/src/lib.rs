//! Bridge to the real LogLine Engine.
//!
//! This crate must not reimplement the Engine walk, confirmed_by pivot,
//! branch selection, status transition, or hash semantics.

use labd_act_store::LogLineActEnvelope;

/// Operation requested from the Engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineOperation {
    /// Confirmar operation at the boundary.
    Confirmar,
    /// Admitir operation at the boundary.
    Admitir,
    /// Rejeitar operation at the boundary.
    Rejeitar,
}

/// Output captured from Engine execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineRunOutput {
    /// Opaque runtime LogLine bytes/value reference captured from the real Engine.
    pub runtime_logline_ref: String,
    /// Acts emitted by the real Engine.
    pub emitted_acts: Vec<LogLineActEnvelope>,
}

/// Bridge error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineBridgeError {
    /// Engine binary/crate/sidecar was unavailable.
    Unavailable,
    /// Engine rejected the input.
    Rejected,
}

/// Port for the real LogLine Engine.
pub trait LogLineEnginePort {
    /// Run one Act through the real Engine.
    fn run_act(
        &self,
        act: LogLineActEnvelope,
        operation: EngineOperation,
        evidence: Vec<String>,
    ) -> Result<EngineRunOutput, EngineBridgeError>;
}
