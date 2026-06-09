# Santo Andre Laboratory / minilab.work Runtime Specification

This specification governs the Santo Andre Laboratory / minilab.work runtime implementation.
It does not redefine LogLine canon.
It operates around the real Engine, the real Constitutional Runtime, and the content-addressed LogLine Act as the only durable semantic object.

## Metabolism

```text
human signal -> constitutional admission -> Act -> timeline -> ruler -> Engine -> queue -> worker -> evidence -> receipt/ghost -> projection
```

## Semantic boundary

```text
LogLine Act = durable semantic truth.
Everything else = projection, index, cache, queue, blob, view, or operational materialization.
```

## Runtime parts

- Constitutional Runtime: vertical admission from human/LLM/process/policy context into admissible or rejected Acts.
- Engine: horizontal runtime over the 9-slot form; pivots on `confirmed_by`, selects branch, emits state movement.
- Ruler: non-blocking temporal cursor over Earth time and the timeline.
- Queue: projection of dispatchable Acts.
- Worker: bounded muscle; executes work and returns evidence/report Acts.
- Receipt/Ghost: Acts that close scoped truth or preserve absence/doubt/blockage.
- UI: projection of the Lab breathing.

## Minimal living loop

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
