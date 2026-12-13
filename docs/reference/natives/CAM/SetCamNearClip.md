---
name: SetCamNearClip
kind: native
category: CAM
status: experimental
confidence: strong
---

# SetCamNearClip

Sets the near clipping distance of a scripted camera.

```lua
SetCamNearClip(camera: Cam, distance: number): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `distance` (number): Near clipping distance in metres, with a minimum of 0.01. Observed value 0.05.

## Returns

No return value.

## Notes

Client only.

See also: SetCamFocusDistance, SetCamDofParams, SetCamFarClip
