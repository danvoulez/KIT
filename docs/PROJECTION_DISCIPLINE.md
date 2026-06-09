# PROJECTION_DISCIPLINE

Projection is rebuildable.

If a projection cannot be dropped and rebuilt from `logline_acts`, it has become hidden truth and is wrong.

## Projection tables

```text
projection_today
projection_timeline
projection_due
projection_queue
projection_receipts
projection_ghosts
projection_registry
projection_machines
projection_workflows
projection_policies
```

## Allowed operational mutation

Projection rows may update for efficiency.

Examples:

```text
projection_queue.claimed_at
projection_queue.claimed_by
projection_queue.status
projection_timeline.render_order
```

## Semantic rule

Operational projection mutation is not truth.

Semantic truth only appears when a new LogLine Act is appended.
