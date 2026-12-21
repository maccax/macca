---
name: StopCinematicCamShaking
kind: native
category: CAM
status: stable
confidence: verified
---

# StopCinematicCamShaking

Stops cinematic camera shakes.

```lua
StopCinematicCamShaking(immediate: boolean): void
```

## Parameters

- `immediate` (boolean): True to stop immediately, false to let the shake fade.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StopCinematicCamShaking(true)
```
