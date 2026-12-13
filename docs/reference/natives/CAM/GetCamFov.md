---
name: GetCamFov
kind: native
category: CAM
status: experimental
confidence: verified
---

# GetCamFov

Reads the field of view of a scripted camera in degrees.

```lua
GetCamFov(camera: Cam): number
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.

## Returns

Camera field of view in degrees.

## Notes

Client only.

See also: SetCamFov, CreateCameraWithParams, SetCamParams
