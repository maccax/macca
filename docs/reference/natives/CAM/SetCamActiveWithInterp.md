---
name: SetCamActiveWithInterp
kind: native
category: CAM
status: experimental
confidence: strong
---

# SetCamActiveWithInterp

Activates the destination camera and interpolates from a second camera.

```lua
SetCamActiveWithInterp(toCamera: Cam, fromCamera: Cam, durationMs: integer, positionCurve: integer, rotationCurve: integer): void
```

## Parameters

- `toCamera` (Cam): Destination scripted camera, activated by this call.
- `fromCamera` (Cam): Source scripted camera, distinct from the destination.
- `durationMs` (integer): Duration in milliseconds. Observed values 500, 2000, 8000.
- `positionCurve` (integer): Interpolation curve selector applied to the position channel. Accepted selectors are 0 to 41. Observed values 4, 5, 21.
- `rotationCurve` (integer): Interpolation curve selector for orientation and related channels. Accepted selectors are 0 to 41. Observed value 21.

## Returns

No return value.

## Notes

Client only.

See also: CreateCameraWithParams, SetCamParams, DetachCam, DestroyCam
