---
name: TaskLeaveVehicle
kind: function
category: TASK
status: stable
confidence: verified
---

# TaskLeaveVehicle

Makes a ped get out of their vehicle.

```lua
TaskLeaveVehicle(ped: Ped, vehicle: Vehicle, flags?: integer): void
```

## Parameters

- `ped` (Ped): The ped.
- `vehicle` (Vehicle): The vehicle.
- `flags` (integer): 0 by default: the ordinary way out.

## Returns

No return value.

## Notes

Client only. They leave the one they are in, whatever the second argument says. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
TaskLeaveVehicle(ped, GetVehiclePedIsIn(ped), 0)
```

See also: TaskLeaveAnyVehicle, TaskEnterVehicle
