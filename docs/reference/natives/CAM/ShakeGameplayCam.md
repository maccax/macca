---
name: ShakeGameplayCam
kind: native
category: CAM
status: experimental
confidence: strong
---

# ShakeGameplayCam

Starts a shake pattern on the gameplay camera.

```lua
ShakeGameplayCam(shakeHash: Hash, amplitude: number): void
```

## Parameters

- `shakeHash` (Hash): 32-bit name hash of the camera shake pattern.
- `amplitude` (number): Relative shake amplitude, without a distance unit. A maximum is unconfirmed. Observed values 0.2, 1.

## Returns

No return value.

## Notes

Client only.

See also: ShakeCam, StopGameplayCamShaking, IsCamShaking, IsGameplayCamShaking
