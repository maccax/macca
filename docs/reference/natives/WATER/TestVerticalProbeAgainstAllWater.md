---
name: TestVerticalProbeAgainstAllWater
kind: native
category: WATER
status: stable
confidence: verified
---

# TestVerticalProbeAgainstAllWater

Probes vertically for water and writes the elevation. The unsigned result is a probe code.

```lua
TestVerticalProbeAgainstAllWater(position: vector3, waterFlags: integer): (uint32, number)
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `waterFlags` (integer): Bit mask controlling the water probe. Accepted combinations extend beyond the examples.

## Returns

- `status` (uint32): 0 on failure. Codes 1 and 2 both supply a height. The distinction between those two hit classes is unconfirmed.
- `height` (number): Water surface elevation.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local status, height = TestVerticalProbeAgainstAllWater(GetEntityCoords(PlayerPedId()), 0)
print(status, height)
```

See also: GetGroundZAndNormalFor3dCoord, GetWaterHeight, GetWaterHeightNoWaves, GetGroundZAndMaterialFor3dCoord
