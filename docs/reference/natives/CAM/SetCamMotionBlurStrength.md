---
name: SetCamMotionBlurStrength
kind: native
category: CAM
status: experimental
confidence: strong
---

# SetCamMotionBlurStrength

Sets motion blur strength for a scripted camera.

```lua
SetCamMotionBlurStrength(camera: Cam, blurStrength: number): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `blurStrength` (number): Motion blur strength, clamped to the interval 0 to 100. Observed value 0.

## Returns

No return value.

## Notes

Client only.

See also: AllowMotionBlurDecay
