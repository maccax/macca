---
name: Unnamed_13875
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# Unnamed_13875

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a record by code and a one-byte selector. Returns the second 32-bit word from the matching entry, or zero. Its use in persistent-character lookups is provisional.

```lua
Unnamed_13875(recordCode: uint32, selector: uint32): uint32
```

## Parameters

- `recordCode` (uint32): Code identifying the requested record.
- `selector` (uint32): Only the low eight bits are read. The full set of supported selectors is not known yet.

## Returns

Second 32-bit word of the entry, or zero when absent.

## Notes

Experimental client call. The client has no matching result marker. This call discards the result.

Nobody knows its real name yet: `Unnamed_13875` is a placeholder. An idea? Open an issue.
