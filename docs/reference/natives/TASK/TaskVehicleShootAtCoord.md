---
name: TaskVehicleShootAtCoord
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskVehicleShootAtCoord

Tells a vehicle occupant to shoot towards a position.

```lua
TaskVehicleShootAtCoord(ped: Ped, aimPosition: vector3, firingTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `aimPosition` (vector3): World position used for aiming.
- `firingTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.

## Returns

No return value.

## Notes

Client only.
