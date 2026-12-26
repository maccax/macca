---
name: ClearScriptRecordValue
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# ClearScriptRecordValue

Clears the stored value of a record group.

```lua
ClearScriptRecordValue(groupId: integer): void
```

## Parameters

- `groupId` (integer): Record group ID.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearScriptRecordValue(0)
```
