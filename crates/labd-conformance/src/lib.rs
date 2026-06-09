//! Conformance gates for the runtime wrapper.

/// Hard targets that must remain zero.
pub const HARD_TARGETS: [&str; 6] = [
    "false_closure_rate",
    "false_ok_from_missing_evidence",
    "model_output_as_evidence",
    "worker_closed_receipt",
    "projection_claimed_canon",
    "scheduler_bypassed_engine",
];

/// Returns whether a metric is a hard zero target.
pub fn is_hard_zero_target(metric: &str) -> bool {
    HARD_TARGETS.contains(&metric)
}

#[cfg(test)]
mod tests {
    use super::is_hard_zero_target;

    #[test]
    fn worker_closed_receipt_is_hard_zero() {
        assert!(is_hard_zero_target("worker_closed_receipt"));
    }

    #[test]
    fn scheduler_bypass_is_hard_zero() {
        assert!(is_hard_zero_target("scheduler_bypassed_engine"));
    }
}
