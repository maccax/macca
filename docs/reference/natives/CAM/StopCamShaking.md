---
name: StopCamShaking
kind: native
category: CAM
status: experimental
confidence: strong
---

# StopCamShaking

Stops shaking a scripted camera.

```lua
StopCamShaking(camera: Cam, immediate: boolean): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `immediate` (boolean): Requests an immediate stop when true and a wind-down when false.

## Returns

No return value.

## Notes

Client only.

See also: ShakeCam, StopGameplayCamShaking, ShakeGameplayCam, IsCamShaking
