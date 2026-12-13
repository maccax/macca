---
name: StopGameplayCamShaking
kind: native
category: CAM
status: experimental
confidence: strong
---

# StopGameplayCamShaking

Stops shaking the gameplay camera.

```lua
StopGameplayCamShaking(immediate: boolean): void
```

## Parameters

- `immediate` (boolean): Requests an immediate stop when true and a wind-down when false.

## Returns

No return value.

## Notes

Client only.

See also: ShakeCam, ShakeGameplayCam, IsCamShaking, IsGameplayCamShaking
