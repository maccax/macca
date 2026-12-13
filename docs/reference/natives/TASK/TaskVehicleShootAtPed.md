---
name: TaskVehicleShootAtPed
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskVehicleShootAtPed

Tells a vehicle occupant to shoot at a ped.

```lua
TaskVehicleShootAtPed(ped: Ped, targetPed: Ped, firingTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `firingTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.

## Returns

No return value.

## Notes

Client only.
