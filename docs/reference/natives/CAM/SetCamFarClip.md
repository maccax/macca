---
name: SetCamFarClip
kind: native
category: CAM
status: experimental
confidence: strong
---

# SetCamFarClip

Sets the far clipping distance of a scripted camera.

```lua
SetCamFarClip(camera: Cam, distance: number): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `distance` (number): Distance in world metres.

## Returns

No return value.

## Notes

Client only.

See also: SetCamFocusDistance, SetCamDofParams, SetCamNearClip
