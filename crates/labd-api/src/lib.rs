//! HTTP API boundary names.
//!
//! The API must avoid semantic CRUD. It submits Acts and reads projections.

/// Public API routes.
pub const ROUTES: [&str; 7] = [
    "POST /v1/acts/propose",
    "POST /v1/acts/submit",
    "GET /v1/acts/{content_hash}",
    "GET /v1/timeline",
    "GET /v1/projections/today",
    "GET /v1/projections/queue",
    "GET /v1/events",
];

/// Forbidden semantic CRUD routes.
pub const FORBIDDEN_ROUTES: [&str; 4] = [
    "POST /workorders",
    "PATCH /workorders/:id/done",
    "POST /receipts",
    "PATCH /machines/:id",
];
