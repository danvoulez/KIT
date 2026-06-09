# LOG_LINE_CURRENT

This file fixes the jurisdiction for this runtime.

## Authority

The only durable semantic truth is the content-addressed LogLine Act.

A LogLine Act contains the required 9-slot tuple:

```text
who
did
this
when
confirmed_by
if_ok
if_doubt
if_not
status
```

The Act carries three hashes:

```text
tuple_hash
content_hash
envelope_hash
```

`content_hash` is the Act address.

```text
act_address = logline:act:sha256:<content_hash>
```

## Non-authorities

The following are never semantic truth:

```text
PostgreSQL rows
projection tables
queue rows
blob rows
frontend state
menu state
worker output
model output
provider status codes
reports without receipt review
```

## Commit doctrine

Every state movement is a new LogLine Act.

Never mutate an old Act to create a new truth.
