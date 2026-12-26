---
name: RemoveScriptRecordFlags
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# RemoveScriptRecordFlags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears the selected record flags and leaves other flags unchanged. Reports a change only if a flag was cleared.

```lua
RemoveScriptRecordFlags(recordId: uint32, mask: uint32): void
```

## Parameters

- `recordId` (uint32): Record ID.
- `mask` (uint32): Mask of flags to clear.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RemoveScriptRecordFlags(recordId, mask)
```
