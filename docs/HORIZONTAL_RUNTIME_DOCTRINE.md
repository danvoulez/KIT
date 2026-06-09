# HORIZONTAL_RUNTIME_DOCTRINE

The LogLine Engine is the runtime horizontal of the Lab.

The Ruler is a non-blocking cursor over Earth time and the timeline.

```text
Ruler observes.
Engine admits movement.
Queue holds consequence.
Worker touches reality.
Evidence returns.
Receipt or Ghost preserves the result.
```

## Ruler rules

```text
Ruler never waits for Worker.
Ruler never executes Worker.
Ruler never enqueues without Engine.
Ruler never closes Receipt.
Ruler never mutates an old Act.
```

## Due event path

```text
scheduled Act due at T
-> Ruler emits observed_due Act
-> Engine evaluates observed_due
-> Engine emits requested_execution or block/ghost movement
-> Queue projection materializes dispatchable work
-> Worker runs later
```
