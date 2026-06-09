# Santo Andre Lab Runtime / minilab.work

This repository does not implement a new LogLine.

It operates a Lab around the real LogLine Engine and the real Constitutional Runtime.

The only durable semantic object is the content-addressed LogLine Act.

Everything else is projection.

## Sovereign rule

```text
There is only LogLine Act as durable semantic truth.
Everything else is projection, index, cache, queue, blob, view, or operational materialization.
```

## Living cycle

```text
human signal
-> constitutional admission
-> Act
-> timeline
-> ruler
-> Engine
-> queue
-> worker
-> evidence
-> receipt/ghost
-> projection
```

## Build order

1. Act Store: `logline_acts`, canonical bytes, three hashes, append-only trigger.
2. Engine Bridge: call the real Engine; do not reimplement the walk.
3. Constitutional Bridge: call the real Constitutional Runtime; do not reimplement admission.
4. Ruler: non-blocking time cursor; emits observations and submits them through Engine.
5. Projections: rebuildable views derived from Acts.
6. Queue + Worker: workers execute bounded work and return evidence/report Acts.
7. Receipt/Ghost: closure or preserved absence as Acts.
8. TypeScript UI: proposes, transports and renders; never decides truth.

## Hard prohibitions

```text
no semantic tables except logline_acts
no update/delete on logline_acts
no frontend-authored authoritative hash
no worker-authored receipt closure
no scheduler/ruler bypassing Engine
no projection claiming canon
no local reimplementation of Engine walk
no local reimplementation of Constitutional admission
no state transition without a new Act
no blob/evidence/report treated as closure
```

## First organism

```text
write messy note
-> proposed Act
-> admitted scheduled Act
-> ruler observes due
-> engine emits requested_execution
-> queue projection materializes
-> worker reports evidence
-> receipt/ghost Act
-> UI projection updates
```
