---
name: GetGroundZAndMaterialFor3dCoord
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetGroundZAndMaterialFor3dCoord

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Samples the ground and writes its elevation, material name key and an additional hit code.

```lua
GetGroundZAndMaterialFor3dCoord(position: vector3, firstMask: uint32, secondMask: uint32, heightOut: address[4], materialOut: address[4], flagsOut: address[4]): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in metres.
- `firstMask` (uint32): First probe mask. Individual bits are unknown.
- `secondMask` (uint32): Second probe mask, processed separately.
- `heightOut` (address[4]): Writable four-byte output for the ground height as a single-precision number.
- `materialOut` (address[4]): Writable four-byte output for the material key.
- `flagsOut` (address[4]): Writable four-byte output for contact flags.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding.

See also: GetGroundZAndNormalFor3dCoord, GetWaterHeight, TestVerticalProbeAgainstAllWater, GetWaterHeightNoWaves
