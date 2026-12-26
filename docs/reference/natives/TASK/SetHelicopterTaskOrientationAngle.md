---
name: SetHelicopterTaskOrientationAngle
kind: native
category: TASK
status: stable
confidence: verified
---

# SetHelicopterTaskOrientationAngle

Enables orientation control for a helicopter task and replaces its angle.

```lua
SetHelicopterTaskOrientationAngle(helicopter: Entity, flightAngle: number): void
```

## Parameters

- `helicopter` (Entity): Valid helicopter controlled by a flight task.
- `flightAngle` (number): Angle in degrees, brought back to one turn around zero.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- heli: a helicopter that follows a flight task
SetHelicopterTaskOrientationAngle(heli, 90.0)
```
