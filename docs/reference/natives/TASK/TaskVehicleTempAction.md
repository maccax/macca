---
name: TaskVehicleTempAction
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleTempAction

Makes the driver perform a temporary driving action.

```lua
TaskVehicleTempAction(ped: Ped, vehicle: Vehicle, actionId: integer, durationMs: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `actionId` (integer): Numeric code selecting a driving manoeuvre. Observed values include 3, 33, 22, 34, 38.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include 1000, 4000, 2000, 3000, 1200, 5500, 9500.

## Returns

No return value.

## Notes

Client only. Action codes 3, 22, 33, 34 and 38 occur with timed manoeuvres. Their individual effects are unconfirmed. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then TaskVehicleTempAction(PlayerPedId(), car, 3, 2000) end
```
