---
name: Unnamed_14106
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# Unnamed_14106

Replaces one byte in the second 32-bit word of a group record's flag set.

```lua
Unnamed_14106(recordCode: uint32, value: uint32): void
```

## Parameters

- `recordCode` (uint32): Code identifying the requested record.
- `value` (uint32): Value written to a byte in the flag word. Only the low eight bits are retained. Observed literals include 7, 8, 3, 5.

## Returns

No return value.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_14106` is a placeholder. An idea? Open an issue.
