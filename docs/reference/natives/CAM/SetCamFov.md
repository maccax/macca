---
name: SetCamFov
kind: native
category: CAM
status: experimental
confidence: verified
---

# SetCamFov

Sets the field of view of a scripted camera in degrees.

```lua
SetCamFov(camera: Cam, fov: number): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `fov` (number): Field of view in degrees, clamped to 1 to 130 inclusive. Observed values 30, 32.5, 68.

## Returns

No return value.

## Notes

Client only.

See also: CreateCameraWithParams, SetCamParams, GetCamFov
