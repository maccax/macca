---
name: Unnamed_13875
kind: native
category: PERSCHAR
status: experimental
confidence: probable
---

# Unnamed_13875

Looks up a record by code and a one-byte selector. Returns the second 32-bit word from the matching entry, or zero. Its use in persistent-character lookups is provisional.

```lua
Unnamed_13875(recordCode: uint32, selector: uint32): uint32
```

## Parameters

- `recordCode` (uint32): Code identifying the requested record.
- `selector` (uint32): Only the low eight bits are read. The full set of supported selectors is unresolved. Observed literals include 1, 2.

## Returns

Second 32-bit word of the entry, or zero when absent.

## Notes

Experimental client call. The client has no matching result marker. This call discards the result.

Nobody knows its real name yet: `Unnamed_13875` is a placeholder. An idea? Open an issue.
