---
name: TaskVehicleTempActionWithOptions
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleTempActionWithOptions

Requests a temporary maneuver with two additional options. Accepts a positive duration or -1.

```lua
TaskVehicleTempActionWithOptions(ped: Ped, taskVehicle: Vehicle, tempAction: integer, tempDuration: integer, taskOptionA: boolean = false, taskOptionB: boolean = false): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `taskVehicle` (Vehicle): Valid vehicle to receive the task.
- `tempAction` (integer): Temporary maneuver code supported by this vehicle.
- `tempDuration` (integer): Strictly positive duration or -1 for special handling.
- `taskOptionA` (boolean): First command option. Effect not confirmed yet.
- `taskOptionB` (boolean): Second command option. Effect not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then TaskVehicleTempActionWithOptions(PlayerPedId(), car, 3, 2000) end
```
