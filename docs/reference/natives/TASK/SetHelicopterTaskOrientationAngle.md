---
name: SetHelicopterTaskOrientationAngle
kind: native
category: TASK
status: experimental
confidence: verified
---

# SetHelicopterTaskOrientationAngle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Enables orientation control for a helicopter task and replaces its angle in radians.

```lua
SetHelicopterTaskOrientationAngle(helicopter: Entity, flightAngle: number): void
```

## Parameters

- `helicopter` (Entity): Valid helicopter controlled by a flight task.
- `flightAngle` (number): Angle in radians wrapped to one turn around zero.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetHelicopterTaskOrientationAngle(helicopter, flightAngle)
```
