---
name: Unnamed_15481
kind: native
category: PLAYER
status: experimental
confidence: guess
---

# Unnamed_15481

Looks up a record by key and variant and copies 32 bytes to the output on success. Zero selects the default variant.

```lua
Unnamed_15481(recordKey: uint32, variant: uint32, record: output buffer): boolean
```

## Parameters

- `recordKey` (uint32): Primary record lookup key.
- `variant` (uint32): Eight-bit variant selector. Zero requests the default. Observed values (0).
- `record` (output buffer): Writable output storage of 32 bytes.

## Returns

True if the record was found. A failed search writes 32 zero bytes.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_15481` is a placeholder. An idea? Open an issue.
