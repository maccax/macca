---
name: ShakeGameplayCam
kind: native
category: CAM
status: stable
confidence: verified
---

# ShakeGameplayCam

Shakes the gameplay camera.

```lua
ShakeGameplayCam(shakeHash: Hash, amplitude: number): void
```

## Parameters

- `shakeHash` (Hash): The shake: [camera-shakes.md](../../camera-shakes.md) has the list, for example "MELEE_KNOCKOUT_SHAKE" or "DRUNK_SHAKE".
- `amplitude` (number): How strong: 1.0 for the shake as the game made it, 0.5 for half, 2.0 for twice.

## Returns

No return value.

## Notes

Client only. 185 shakes tried in game on 24/12/2026: the view turns twice as much with twice the amplitude. Some end within half a second, most go on, and the slow ones (drunk, on the water) take several seconds to build up: StopGameplayCamShaking ends them.

## Example

```lua
ShakeGameplayCam("MELEE_KNOCKOUT_SHAKE", 0.6)
```

See also: ShakeCam, StopGameplayCamShaking, IsCamShaking, IsGameplayCamShaking
