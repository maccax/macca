---
name: AddScriptRecordPoint
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# AddScriptRecordPoint

Appends a position to the point list of a script record.

```lua
AddScriptRecordPoint(recordId: uint32, position: vector3): void
```

## Parameters

- `recordId` (uint32): Script record ID.
- `position` (vector3): World position.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddScriptRecordPoint(0, GetEntityCoords(PlayerPedId()))
```
