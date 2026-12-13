---
name: GetGroundZAndMaterialFor3dCoord
kind: native
category: MISC
status: experimental
confidence: guess
---

# GetGroundZAndMaterialFor3dCoord

Samples the ground and writes its elevation, material name key and an additional hit code.

```lua
GetGroundZAndMaterialFor3dCoord(position: vector3, traceMask: integer, collisionMask: integer, groundZ: out number, material: out Hash, hitInfo: out integer): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `traceMask` (integer): Selection mask used for the ground probe. The exact bit assignments are unresolved.
- `collisionMask` (integer): Selection mask used for the ground probe. The exact bit assignments are unresolved.
- `groundZ` (out number): Writable floating-point elevation in world units along the vertical axis.
- `material` (out Hash): Writable material name key for the sampled surface.
- `hitInfo` (out integer): Writable supplementary hit information. The bit definitions remain unresolved.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: GetGroundZAndNormalFor3dCoord, GetWaterHeight, TestVerticalProbeAgainstAllWater, GetWaterHeightNoWaves
