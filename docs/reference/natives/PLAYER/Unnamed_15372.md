---
name: Unnamed_15372
kind: native
category: PLAYER
status: experimental
confidence: guess
---

# Unnamed_15372

Copies the local ped’s selected slot to a four-word record when available. Slots 0 through 9 pass the range check. Returns whether the record was written.

```lua
Unnamed_15372(record: output buffer, slot: uint32): boolean
```

## Parameters

- `record` (output buffer): Writable output storage of 16 bytes.
- `slot` (uint32): Index from 0 through 9. Observed values (3, 4, 1).

## Returns

True if the selected slot was found and its record was written.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_15372` is a placeholder. An idea? Open an issue.
