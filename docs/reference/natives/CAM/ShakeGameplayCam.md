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

- `shakeHash` (Hash): The shake: camera-shakes.md has the list, for example "MELEE_KNOCKOUT_SHAKE" or "DRUNK_SHAKE".
- `amplitude` (number): How strong: 1.0 for the shake as it is made, less to soften it.

## Returns

No return value.

## Notes

Client only. 185 shakes tried in game on 24/12/2026. Some end within half a second, most go on: StopGameplayCamShaking ends them.

## Example

```lua
ShakeGameplayCam("MELEE_KNOCKOUT_SHAKE", 0.6)
```

See also: ShakeCam, StopGameplayCamShaking, IsCamShaking, IsGameplayCamShaking
