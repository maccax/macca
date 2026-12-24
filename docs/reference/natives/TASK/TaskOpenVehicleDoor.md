---
name: TaskOpenVehicleDoor
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskOpenVehicleDoor

Requests opening a seat door. The third argument accepts -1 or a positive integer. All positive values have the same effect.

```lua
TaskOpenVehicleDoor(ped: Ped, vehicle: Vehicle, timeoutMode: integer, seatIndex: integer, moveBlendRatio: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `timeoutMode` (integer): -1, or a positive integer: every positive value does the same.
- `seatIndex` (integer): Seat relative to the driver. -1 selects the driver and 0 the first passenger. Available seats depend on the model.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- I open the door of the driver of this car
local function openIt(car)
    TaskOpenVehicleDoor(PlayerPedId(), car, -1, -1, 1.0)
end
```
