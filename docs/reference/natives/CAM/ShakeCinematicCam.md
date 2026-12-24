---
name: ShakeCinematicCam
kind: native
category: CAM
status: stable
confidence: verified
---

# ShakeCinematicCam

Starts a cinematic camera shake.

```lua
ShakeCinematicCam(shakeHash: Hash, amplitude: number): void
```

## Parameters

- `shakeHash` (Hash): Shake preset hash.
- `amplitude` (number): Shake intensity.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ShakeCinematicCam('HAND_SHAKE', 1.0)
```
