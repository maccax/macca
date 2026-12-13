---
name: GetVehicleEngineHealth
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# GetVehicleEngineHealth

Returns the engine condition on a scale of 0 to 1, with 1 for a new engine.

```lua
GetVehicleEngineHealth(vehicle: Vehicle): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.

## Returns

The engine condition on a scale of 0 to 1, with 1 for a new engine.

## Notes

Client only. A failed engine lookup can also give 1.0. Check that the vehicle exists before interpreting this value.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then print(GetVehicleEngineHealth(vehicle)) end
```

See also: SetVehicleEngineHealth, SetVehicleFixed
