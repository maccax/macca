---
name: GetGroundZAndNormalFor3dCoord
kind: native
category: MISC
status: experimental
confidence: guess
---

# GetGroundZAndNormalFor3dCoord

Samples ground elevation and surface normal at a world point. The return value indicates a hit.

```lua
GetGroundZAndNormalFor3dCoord(position: vector3, groundZ: out number, normal: out vector3): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `groundZ` (out number): Writable floating-point elevation in world units along the vertical axis.
- `normal` (out vector3): Writable three-component surface normal at the contact point.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: GetWaterHeight, TestVerticalProbeAgainstAllWater, GetWaterHeightNoWaves, GetGroundZAndMaterialFor3dCoord
