---
name: GetGroundZAndMaterialFor3dCoord
kind: native
category: MISC
status: experimental
confidence: probable
---

# GetGroundZAndMaterialFor3dCoord

Samples the ground and writes its elevation, material name key and an additional hit code.

```lua
GetGroundZAndMaterialFor3dCoord(position: vector3, firstMask: uint32, secondMask: uint32, heightOut: int64, materialOut: int64, flagsOut: int64): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `firstMask` (uint32): First mask.
- `secondMask` (uint32): Second mask.
- `heightOut` (int64): Height out.
- `materialOut` (int64): Material out.
- `flagsOut` (int64): Flags out.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding. Signature revised on 18/12/2026 from the reverse study; the description may predate it.

## Example

```lua
-- No supported Lua call for this operation.
```

See also: GetGroundZAndNormalFor3dCoord, GetWaterHeight, TestVerticalProbeAgainstAllWater, GetWaterHeightNoWaves
