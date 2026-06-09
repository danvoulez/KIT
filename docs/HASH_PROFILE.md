# HASH_PROFILE

## Required hashes

```text
tuple_hash
content_hash
envelope_hash
```

## tuple_hash

Hash of the mandatory semantic tuple:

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

Formula:

```text
tuple_hash = sha256(canonicalize(extract_9_slots(act)))
```

Purpose: prove the minimal semantic identity of the Act.

## content_hash

Hash of the complete canonical LogLine Act, excluding self-referential identity fields such as `id` and `hashes`.

Formula:

```text
content_hash = sha256(canonicalize(act_without_id_and_hashes))
```

Purpose: address the Act.

```text
act:<content_hash>
logline:act:sha256:<content_hash>
```

## envelope_hash

Hash of the transport/reception/signature/origin envelope, excluding `envelope_hash` itself.

Formula:

```text
envelope_hash = sha256(canonicalize(envelope_without_envelope_hash))
```

## Canonical bytes

`canonical_bytes` must be stored exactly as bytes.

`jsonb` is query cache, not the byte authority for hashing.

## Golden tests

Required cases:

```text
same Act -> same tuple_hash
same Act -> same content_hash
same envelope -> same envelope_hash
changing transport only -> tuple_hash same, envelope_hash changes
changing one slot -> tuple_hash changes
changing hashes/id only -> content_hash unchanged
```
