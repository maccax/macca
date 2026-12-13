---
name: GetWaterHeight
kind: native
category: WATER
status: experimental
confidence: guess
---

# GetWaterHeight

Looks up the water surface elevation including waves. Returns whether water was found.

```lua
GetWaterHeight(position: vector3, height: out number): boolean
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

See also: GetGroundZAndNormalFor3dCoord, TestVerticalProbeAgainstAllWater, GetWaterHeightNoWaves, GetGroundZAndMaterialFor3dCoord
