---
name: GetSafeCoordForPed
kind: native
category: PATH
status: stable
confidence: verified
---

# GetSafeCoordForPed

Searches for a suitable pedestrian position and writes it on success.

```lua
GetSafeCoordForPed(position: vector3, pavementFilter: boolean, nodeFlags: integer): (boolean, vector3)
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `pavementFilter` (boolean): Pedestrian placement filter. A pavement restriction is a candidate interpretation.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are unconfirmed.

## Returns

- `found` (boolean): True for a successful query. Consume the output fields only on success.
- `positionOut` (vector3): Resulting world position.

## Notes

Client only. Checked in game on 19/12/2026: a place on the ground less than a metre from the given point.

## Example

```lua
local found, positionOut = GetSafeCoordForPed(GetEntityCoords(PlayerPedId()), true, 0)
print(found, positionOut)
```
