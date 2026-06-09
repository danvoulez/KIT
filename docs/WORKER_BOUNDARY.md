# WORKER_BOUNDARY

Workers are muscle, not judges.

## Allowed

```text
claim projected work
execute bounded allowed actions
write blobs
return reported_execution Act
return evidence Acts
return failure Acts
```

## Forbidden

```text
close receipt
mark work semantically done by row update
mutate old Act
bypass Engine
expand capability beyond requested_execution Act
use provider success as truth
```

## Worker report shape

A worker report can support closure, but never is closure.

```text
reported_execution Act -> receipt review -> closed_receipt or preserved_absence Act
```
