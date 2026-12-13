---
name: Unnamed_14449
kind: native
category: UNKNOWN
status: experimental
confidence: probable
---

# Unnamed_14449

Looks up a 64-bit key in one of four slots and returns an unsigned record value.

```lua
Unnamed_14449(recordKey: int64, slot: uint32): uint32
```

## Parameters

- `recordKey` (int64): Key used to look up the record. Eight-byte input. Its encoding is unresolved.
- `slot` (uint32): One of four slots, indexed from 0 to 3. Observed values (0).

## Returns

Unsigned 32-bit result.

## Notes

The current result markers cannot retrieve this unsigned result. The example discards it.

Nobody knows its real name yet: `Unnamed_14449` is a placeholder. An idea? Open an issue.
