---
name: GetGroundZAndNormalFor3dCoord
kind: native
category: MISC
status: stable
confidence: verified
---

# GetGroundZAndNormalFor3dCoord

Samples ground elevation and surface normal at a world point. The return value indicates a hit.

```lua
GetGroundZAndNormalFor3dCoord(position: vector3): (boolean, number, vector3)
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

- `found` (boolean): True for a successful query. Consume the output fields only on success.
- `groundZ` (number): Ground elevation if found is true.
- `normal` (vector3): Surface normal at the contact point.

## Notes

Client only. Checked in game on 19/12/2026: the ground height under the player, one metre below their position, and a normal pointing up. It answers false while the place is not loaded: after a long move, ask again until it is true.

## Example

```lua
local found, groundZ, normal = GetGroundZAndNormalFor3dCoord(GetEntityCoords(PlayerPedId()))
print(found, groundZ, normal)
```

See also: GetWaterHeight, TestVerticalProbeAgainstAllWater, GetWaterHeightNoWaves, GetGroundZAndMaterialFor3dCoord
