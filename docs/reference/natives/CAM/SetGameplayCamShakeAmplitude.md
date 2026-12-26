---
name: SetGameplayCamShakeAmplitude
kind: native
category: CAM
status: stable
confidence: strong
---

# SetGameplayCamShakeAmplitude

Changes the amplitude of the current gameplay-camera shake.

```lua
SetGameplayCamShakeAmplitude(amplitude: number): void
```

## Parameters

- `amplitude` (number): Relative shake amplitude, without a distance unit. A maximum is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetGameplayCamShakeAmplitude(1.0)
```

See also: ShakeCam, StopGameplayCamShaking, ShakeGameplayCam, IsCamShaking
