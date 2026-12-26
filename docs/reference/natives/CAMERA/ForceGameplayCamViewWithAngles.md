---
name: ForceGameplayCamViewWithAngles
kind: native
category: CAMERA
status: stable
confidence: strong
---

# ForceGameplayCamViewWithAngles

Forces a camera view with two angles or releases the request.

```lua
ForceGameplayCamViewWithAngles(enabled: boolean, firstAngle: number, secondAngle: number): void
```

## Parameters

- `enabled` (boolean): Forces or releases the view.
- `firstAngle` (number): First angle, in degrees. The game always gives 360.
- `secondAngle` (number): Second angle, in degrees. The game always gives 180.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ForceGameplayCamViewWithAngles(true, 360.0, 180.0)
Wait(5000)
ForceGameplayCamViewWithAngles(false, 360.0, 180.0)
```
