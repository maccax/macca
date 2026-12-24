---
name: TaskVehicleTempActionWithoutDriver
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleTempActionWithoutDriver

Sends a temporary maneuver directly to the vehicle without supplying a driver character.

```lua
TaskVehicleTempActionWithoutDriver(taskVehicle: Vehicle, tempAction: integer, tempDuration: integer): void
```

## Parameters

- `taskVehicle` (Vehicle): Valid vehicle to receive the task.
- `tempAction` (integer): Temporary maneuver code supported by this vehicle.
- `tempDuration` (integer): Strictly positive duration or -1 for special handling.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then TaskVehicleTempActionWithoutDriver(car, 3, 2000) end
```
