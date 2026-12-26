---
name: SetHelicopterTaskTargetAndOrientation
kind: native
category: TASK
status: stable
confidence: strong
---

# SetHelicopterTaskTargetAndOrientation

Sets target and orientation for a helicopter task. A valid entity takes priority over the point.

```lua
SetHelicopterTaskTargetAndOrientation(helicopter: Entity, enabled: boolean, flightOffset: number, flightPoint: vector3, flightTarget: Entity, flightScale: number, flightAngle: number): void
```

## Parameters

- `helicopter` (Entity): Valid helicopter controlled by a flight task.
- `enabled` (boolean): True to enable, false to disable.
- `flightOffset` (number): Angle in degrees, 0 or more, shifted by 90. A negative value selects the fallback.
- `flightPoint` (vector3): Reference point used without a valid target. A zero vector has special handling.
- `flightTarget` (Entity): Optional entity target taking precedence over the point.
- `flightScale` (number): Setting clamped from one through ten. Unit unknown.
- `flightAngle` (number): Angle in degrees, brought back to one turn around zero.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- heli: a helicopter that follows a flight task
SetHelicopterTaskTargetAndOrientation(heli, true, -1.0, vector3(0.0, 0.0, 0.0), PlayerPedId(), 1.0, 0.0)
```
