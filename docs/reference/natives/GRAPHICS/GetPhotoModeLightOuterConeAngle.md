---
name: GetPhotoModeLightOuterConeAngle
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# GetPhotoModeLightOuterConeAngle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the outer cone-angle setting of a photo-mode light in radians.

```lua
GetPhotoModeLightOuterConeAngle(slot: uint32): number
```

## Parameters

- `slot` (uint32): Live photo-mode light slot. Use an index below the current light count. The accessor has no bounds check.

## Returns

Angle in radians.

See also: SetPhotoModeLightOuterConeAngle
