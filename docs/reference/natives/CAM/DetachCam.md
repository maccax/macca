---
name: DetachCam
kind: native
category: CAM
status: experimental
confidence: strong
---

# DetachCam

Detaches a scripted camera from its attachment target.

```lua
DetachCam(camera: Cam): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.

## Returns

No return value.

## Notes

Client only.

See also: CreateCameraWithParams, SetCamActiveWithInterp, SetCamParams, DestroyCam
