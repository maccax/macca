---
name: ShakeGameplayCam
kind: native
category: CAM
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ShakeGameplayCam(shakeHash, 1.0)
```

See also: ShakeCam, StopGameplayCamShaking, IsCamShaking, IsGameplayCamShaking
