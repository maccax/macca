---
name: Unnamed_15122
kind: native
category: UNKNOWN
status: experimental
confidence: probable
---

# Unnamed_15122

Runs a related keyed operation using a 64-bit record identifier in place of an entity reference.

```lua
Unnamed_15122(recordId: int64, selector: integer, entryId: integer): boolean
```

## Parameters

- `recordId` (int64): Identifier used to select the record. Eight-byte input. Its encoding is unresolved.
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved. Observed values (0).
- `entryId` (integer): Identifier used to resolve the entry. Signed 32-bit input. Its valid application range is unresolved. Observed values (0xFFFFFFFF).

## Returns

Boolean result of the test.

Nobody knows its real name yet: `Unnamed_15122` is a placeholder. An idea? Open an issue.
