---
name: GetWaterHeightNoWaves
kind: native
category: WATER
status: experimental
confidence: guess
---

# GetWaterHeightNoWaves

Looks up water elevation with the wave contribution excluded. The return indicates a successful sample.

```lua
GetWaterHeightNoWaves(position: vector3, height: out number): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `height` (out number): Writable floating-point elevation in world units along the vertical axis.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: GetGroundZAndNormalFor3dCoord, GetWaterHeight, TestVerticalProbeAgainstAllWater, GetGroundZAndMaterialFor3dCoord
