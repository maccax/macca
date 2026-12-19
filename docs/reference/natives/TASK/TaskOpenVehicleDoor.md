---
name: TaskOpenVehicleDoor
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskOpenVehicleDoor

Tells the ped to open the door for a particular seat.

```lua
TaskOpenVehicleDoor(ped: Ped, vehicle: Vehicle, timeoutMs: integer, seatIndex: integer, moveBlendRatio: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `timeoutMs` (integer): Time allowed to complete the action, in milliseconds.
- `seatIndex` (integer): Seat relative to the driver. -1 selects the driver and 0 the first passenger. Available seats depend on the model.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskOpenVehicleDoor(PlayerPedId(), GetVehiclePedIsUsing(PlayerPedId()), 0, 0, 1.0)
```
