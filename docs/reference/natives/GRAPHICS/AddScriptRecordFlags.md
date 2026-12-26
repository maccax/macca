---
name: AddScriptRecordFlags
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AddScriptRecordFlags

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddScriptRecordFlags(0, 0)
```
