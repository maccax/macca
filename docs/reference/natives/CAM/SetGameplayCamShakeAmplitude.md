---
name: SetGameplayCamShakeAmplitude
kind: native
category: CAM
status: experimental
confidence: strong
---

# SetGameplayCamShakeAmplitude

Changes the amplitude of the current gameplay-camera shake.

```lua
SetGameplayCamShakeAmplitude(amplitude: number): void
```

## Parameters

- `amplitude` (number): Relative shake amplitude, without a distance unit. A maximum is unconfirmed.

## Returns

No return value.

## Notes

Client only.

See also: ShakeCam, StopGameplayCamShaking, ShakeGameplayCam, IsCamShaking
