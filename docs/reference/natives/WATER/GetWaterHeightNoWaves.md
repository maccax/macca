---
name: GetWaterHeightNoWaves
kind: native
category: WATER
status: stable
confidence: strong
---

# GetWaterHeightNoWaves

Looks up water elevation with the wave contribution excluded. The return indicates a successful sample.

```lua
GetWaterHeightNoWaves(position: vector3): (boolean, number)
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

- `found` (boolean): True for a successful query. Consume the output fields only on success.
- `height` (number): Water surface elevation.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, height = GetWaterHeightNoWaves(GetEntityCoords(PlayerPedId()))
print(found, height)
```

See also: GetGroundZAndNormalFor3dCoord, GetWaterHeight, TestVerticalProbeAgainstAllWater, GetGroundZAndMaterialFor3dCoord
