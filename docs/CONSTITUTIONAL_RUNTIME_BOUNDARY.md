# CONSTITUTIONAL_RUNTIME_BOUNDARY

The Santo Andre runtime must not implement a new Constitutional Runtime.

## Role

The Constitutional Runtime is the vertical admission path.
It determines whether human, LLM, office, process, policy and capability context may become admissible LogLine Acts.

## Allowed

```text
call constitutional-runtime-main as path dependency
call constitutional-runtime-main through local CLI
call constitutional-runtime-main through sidecar process
submit operator context
submit policy context
submit capability context
submit evidence context
persist emitted admission/rejection/doubt Acts
```

## Forbidden

```text
let natural language execute directly
let LLM output become truth
let frontend decide admission
let local labd wrapper invent policy semantics
turn admission state into row status without an Act
```
