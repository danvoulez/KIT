# ENGINE_BOUNDARY

The Santo Andre runtime must not implement a new LogLine Engine.

## Allowed

```text
call engine-main as path dependency
call engine-main through local CLI
call engine-main through sidecar process
capture runtime_logline
store emitted Acts
store Engine error Acts
```

## Forbidden

```text
reimplement confirmed_by::pivot
reimplement status transition rules
reimplement 9-slot walk
reimplement Engine branch selection
let Ruler enqueue without Engine
let Worker close receipt
```

## Doctrine

```text
Canon defines.
Conformance proves.
Engine implements.
Governance evolves.
```
