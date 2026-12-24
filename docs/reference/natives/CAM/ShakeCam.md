---
name: ShakeCam
kind: native
category: CAM
status: stable
confidence: strong
---

# ShakeCam

Applies a named shake pattern to a scripted camera.

```lua
ShakeCam(camera: Cam, shakeHash: Hash, amplitude: number): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `shakeHash` (Hash): 32-bit shake pattern identifier. One pattern used on a scripted camera is 0xEC6AA82D.
- `amplitude` (number): Relative shake amplitude. Examples include 0.05, 0.1 and 0.2.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ShakeCam(cam, shakeHash, 0.05)
```

See also: StopGameplayCamShaking, ShakeGameplayCam, IsCamShaking, IsGameplayCamShaking
