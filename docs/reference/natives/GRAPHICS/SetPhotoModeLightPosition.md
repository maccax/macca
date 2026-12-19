---
name: SetPhotoModeLightPosition
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# SetPhotoModeLightPosition

Sets the position vector of a photo-mode light.

```lua
SetPhotoModeLightPosition(slot: uint32, position: vector3): void
```

## Parameters

- `slot` (uint32): Live photo-mode light slot. Use an index below the current light count. The accessor has no bounds check.
- `position` (vector3): Position of the light in the scene, as x, y and z coordinates.

## Returns

No return value.
