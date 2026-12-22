---
name: IsVehicleScriptTaskActive
kind: native
category: TASK
status: stable
confidence: strong
---

# IsVehicleScriptTaskActive

Checks whether the vehicle is running the requested task after translating the task ID.

```lua
IsVehicleScriptTaskActive(vehicle: Vehicle, vehicleTask: integer): boolean
```

## Parameters

- `vehicle` (Vehicle): Available vehicle or null handle.
- `vehicleTask` (integer): Task type to look for on the vehicle.

## Returns

Checks whether the vehicle is running the requested task after translating the task ID.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleScriptTaskActive(GetVehiclePedIsUsing(PlayerPedId()), 0))
```
