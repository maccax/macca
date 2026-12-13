---
name: IsCamShaking
kind: native
category: CAM
status: experimental
confidence: strong
---

# IsCamShaking

Checks whether a scripted camera has an active shake.

```lua
IsCamShaking(camera: Cam): boolean
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.

## Returns

True if a scripted camera has an active shake.

## Notes

Client only.

See also: ShakeCam, StopGameplayCamShaking, ShakeGameplayCam, IsGameplayCamShaking
