//! Non-blocking Ruler boundary.
//!
//! The Ruler observes due Acts and submits observations through Engine.
//! It must never execute or wait for workers.

use labd_act_store::{ActStore, LogLineActEnvelope};
use labd_engine_bridge::{EngineOperation, LogLineEnginePort};

/// Clock boundary.
pub trait Clock {
    /// Returns current instant as an opaque RFC3339 string at this skeleton stage.
    fn now(&self) -> String;
}

/// Read model for due Acts.
pub trait DueProjection {
    /// Return Act envelopes due at or before `now`.
    fn due_at(&self, now: &str) -> Vec<LogLineActEnvelope>;
}

/// Tick summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickSummary {
    /// Clock instant observed by this tick.
    pub now: String,
    /// Number of due observations submitted to Engine.
    pub submitted_to_engine: usize,
}

/// Ruler implementation over traits.
pub struct Ruler<C, S, E, P> {
    /// Clock.
    pub clock: C,
    /// Append-only Act store.
    pub store: S,
    /// Real Engine port.
    pub engine: E,
    /// Due projection read model.
    pub projections: P,
}

impl<C, S, E, P> Ruler<C, S, E, P>
where
    C: Clock,
    S: ActStore,
    E: LogLineEnginePort,
    P: DueProjection,
{
    /// One non-blocking tick.
    pub fn tick(&self) -> TickSummary {
        let now = self.clock.now();
        let due_acts = self.projections.due_at(&now);
        let mut submitted_to_engine = 0;

        for due in due_acts {
            let output = self.engine.run_act(due, EngineOperation::Confirmar, Vec::new());

            if let Ok(output) = output {
                submitted_to_engine += 1;
                for emitted in output.emitted_acts {
                    let _ = self.store.append(emitted);
                }
            }
        }

        TickSummary {
            now,
            submitted_to_engine,
        }
    }
}
