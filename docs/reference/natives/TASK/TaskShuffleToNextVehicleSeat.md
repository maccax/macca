---
name: TaskShuffleToNextVehicleSeat
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskShuffleToNextVehicleSeat

Tells the ped to move to the next seat inside the vehicle.

```lua
TaskShuffleToNextVehicleSeat(ped: Ped, vehicle: Vehicle, seatOption: integer = 0): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `seatOption` (integer): Selector for this operation. The mapping from codes to behaviours is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskShuffleToNextVehicleSeat(PlayerPedId(), GetVehiclePedIsUsing(PlayerPedId()), 0)
```
