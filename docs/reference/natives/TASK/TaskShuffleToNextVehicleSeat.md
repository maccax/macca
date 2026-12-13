---
name: TaskShuffleToNextVehicleSeat
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskShuffleToNextVehicleSeat

Tells the ped to move to the next seat inside the vehicle.

```lua
TaskShuffleToNextVehicleSeat(ped: Ped, vehicle: Vehicle, seatOption: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `seatOption` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.

## Returns

No return value.

## Notes

Client only.
