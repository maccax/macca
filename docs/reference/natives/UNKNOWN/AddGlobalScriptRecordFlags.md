---
name: AddGlobalScriptRecordFlags
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# AddGlobalScriptRecordFlags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds flags shared by all records and notifies listeners only when they change.

```lua
AddGlobalScriptRecordFlags(mask: uint32): void
```

## Parameters

- `mask` (uint32): Flags to add to the global setting.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- mask: flags to add to the global setting
AddGlobalScriptRecordFlags(mask)
```
