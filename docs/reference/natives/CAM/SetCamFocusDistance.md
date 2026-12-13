---
name: SetCamFocusDistance
kind: native
category: CAM
status: experimental
confidence: strong
---

# SetCamFocusDistance

Sets the camera's depth-of-field focus distance.

```lua
SetCamFocusDistance(camera: Cam, distance: number): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `distance` (number): Distance in world metres. Observed values 0.5, 1.

## Returns

No return value.

## Notes

Client only.

See also: SetCamDofParams, SetCamNearClip, SetCamFarClip
