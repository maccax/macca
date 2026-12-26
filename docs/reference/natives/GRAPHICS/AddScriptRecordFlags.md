---
name: AddScriptRecordFlags
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AddScriptRecordFlags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds flags to a record without clearing existing ones and reports actual changes.

```lua
AddScriptRecordFlags(recordId: uint32, mask: uint32): void
```

## Parameters

- `recordId` (uint32): Script record ID.
- `mask` (uint32): 32-bit set of flags to add.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddScriptRecordFlags(recordId, mask)
```
