---
name: Unnamed_14346
kind: native
category: UNKNOWN
status: experimental
confidence: probable
---

# Unnamed_14346

Selects a channel from 0 through 24 and records the switch alongside the entry. The third physical slot is unused.

```lua
Unnamed_14346(recordKey: integer, channel: uint32, enabled: boolean): uint32
```

## Parameters

- `recordKey` (integer): Key used to look up the record. Signed 32-bit input. Its valid application range is unresolved.
- `channel` (uint32): Channel index from 0 to 24, used to form a single-bit mask. Observed values (6, 7).
- `enabled` (boolean): Switch passed to the operation. Observed values (1, 0).

## Returns

Unsigned 32-bit result.

## Notes

The current result markers cannot retrieve this unsigned result. The example discards it.

Nobody knows its real name yet: `Unnamed_14346` is a placeholder. An idea? Open an issue.
