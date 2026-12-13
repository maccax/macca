---
name: TaskVehicleAimAtCoord
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskVehicleAimAtCoord

Tells a vehicle occupant to aim at a world position.

```lua
TaskVehicleAimAtCoord(ped: Ped, aimPosition: vector3): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `aimPosition` (vector3): World position used for aiming.

## Returns

No return value.

## Notes

Client only.
