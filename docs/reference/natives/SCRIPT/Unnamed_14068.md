---
name: Unnamed_14068
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# Unnamed_14068

Writes a 16-byte identifier, an additional cleared field and a state byte from the selected record.

```lua
Unnamed_14068(entryId: integer, record: output buffer): boolean
```

## Parameters

- `entryId` (integer): Identifier used to resolve the entry. Signed 32-bit input. Its valid application range is unresolved.
- `record` (output buffer): Writable script-owned storage. A matching output binding is required.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_14068` is a placeholder. An idea? Open an issue.
