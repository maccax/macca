---
name: SetHelicopterTaskTargetAndOrientation
kind: native
category: TASK
status: experimental
confidence: strong
---

# SetHelicopterTaskTargetAndOrientation

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets target and orientation for a helicopter task. A valid entity takes priority over the point.

```lua
SetHelicopterTaskTargetAndOrientation(helicopter: Entity, enabled: boolean, flightOffset: number, flightPoint: vector3, flightTarget: Entity, flightScale: number, flightAngle: number): void
```

## Parameters

- `helicopter` (Entity): Valid helicopter controlled by a flight task.
- `enabled` (boolean): True to enable, false to disable.
- `flightOffset` (number): Nonnegative value shifted by half pi. A negative value selects the fallback.
- `flightPoint` (vector3): Reference point used without a valid target. A zero vector has special handling.
- `flightTarget` (Entity): Optional entity target taking precedence over the point.
- `flightScale` (number): Setting clamped from one through ten. Unit unknown.
- `flightAngle` (number): Angle in radians wrapped to one turn around zero.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetHelicopterTaskTargetAndOrientation(helicopter, enabled, flightOffset, flightPoint, flightTarget, flightScale, flightAngle)
```
