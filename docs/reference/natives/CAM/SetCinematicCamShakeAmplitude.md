---
name: SetCinematicCamShakeAmplitude
kind: native
category: CAM
status: stable
confidence: verified
---

# SetCinematicCamShakeAmplitude

Changes the intensity of active cinematic camera shakes.

```lua
SetCinematicCamShakeAmplitude(amplitude: number): void
```

## Parameters

- `amplitude` (number): Shake intensity.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetCinematicCamShakeAmplitude(1.0)
```
