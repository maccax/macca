---
name: ForceGameplayCamViewWithAngles
kind: native
category: CAMERA
status: experimental
confidence: strong
---

# ForceGameplayCamViewWithAngles

Forces a camera view with two angles or releases the request.

```lua
ForceGameplayCamViewWithAngles(enabled: boolean, firstAngle: number, secondAngle: number): void
```

## Parameters

- `enabled` (boolean): Forces or releases the view.
- `firstAngle` (number): First angle, wrapped to a turn when applicable.
- `secondAngle` (number): Second angle in radians, axis not confirmed yet.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ForceGameplayCamViewWithAngles(true, 1.0, 1.0)
```
