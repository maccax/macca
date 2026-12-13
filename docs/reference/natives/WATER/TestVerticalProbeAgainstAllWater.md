---
name: TestVerticalProbeAgainstAllWater
kind: native
category: WATER
status: experimental
confidence: guess
---

# TestVerticalProbeAgainstAllWater

Probes vertically for water and writes the elevation. The unsigned result is a probe code.

```lua
TestVerticalProbeAgainstAllWater(position: vector3, waterFlags: integer, height: out number): uint32
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `waterFlags` (integer): Bit mask controlling the water probe. Accepted combinations extend beyond the examples. Observed examples include 639, 1, 95.
- `height` (out number): Writable floating-point elevation in world units along the vertical axis.

## Returns

0 on failure. Codes 1 and 2 both supply a height. The distinction between those two hit classes is unconfirmed.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: GetGroundZAndNormalFor3dCoord, GetWaterHeight, GetWaterHeightNoWaves, GetGroundZAndMaterialFor3dCoord
