---
name: AddGlobalScriptRecordFlags
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# AddGlobalScriptRecordFlags

Adds flags shared by all records and notifies listeners only when they change.

```lua
AddGlobalScriptRecordFlags(mask: uint32): void
```

## Parameters

- `mask` (uint32): Flags to add to the global setting.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddGlobalScriptRecordFlags(0)
```
