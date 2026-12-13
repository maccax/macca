---
name: AllowMotionBlurDecay
kind: native
category: CAM
status: experimental
confidence: strong
---

# AllowMotionBlurDecay

Controls whether motion blur on this camera can decay.

```lua
AllowMotionBlurDecay(camera: Cam, enabled: boolean): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `enabled` (boolean): True enables the named behaviour and false disables it.

## Returns

No return value.

## Notes

Client only.

See also: SetCamMotionBlurStrength
