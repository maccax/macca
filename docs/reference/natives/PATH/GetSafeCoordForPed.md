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

- `position` (vector3): World-space location as x, y and z in metres.
- `pavementFilter` (boolean): Pedestrian placement filter. A pavement restriction is a candidate interpretation.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are not confirmed yet.

## Returns

- `found` (boolean): True for a successful query. Consume the output fields only on success.
- `positionOut` (vector3): Resulting world position.

## Notes

Client only. Checked in game on 19/12/2026: a place on the ground less than a metre from the given point. It is not always the closest one: with nodeFlags at 16, the places it gives in a street are about four metres apart, and half of 85,563 points one can walk on were more than 1.70 m from the place given (measured on 25/12/2026). Good to put somebody somewhere, not to know whether a point can be walked on.

## Example

```lua
local found, positionOut = GetSafeCoordForPed(GetEntityCoords(PlayerPedId()), true, 0)
print(found, positionOut)
```
