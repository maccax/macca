---
name: SetPhotoModeLightInnerConeAngle
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetPhotoModeLightInnerConeAngle

Sets the inner cone angle of a photo-mode light in radians. The light stores degrees.

```lua
SetPhotoModeLightInnerConeAngle(slot: uint32, angle: number): void
```

## Parameters

- `slot` (uint32): Live photo-mode light slot. Use an index below the current light count. The accessor has no bounds check.
- `angle` (number): Angle in radians. The valid geometric interval is not known yet.

## Returns

No return value.

See also: GetPhotoModeLightInnerConeAngle
