---
name: StopGameplayCamShaking
kind: native
category: CAM
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StopGameplayCamShaking(true)
```

See also: ShakeCam, ShakeGameplayCam, IsCamShaking, IsGameplayCamShaking
