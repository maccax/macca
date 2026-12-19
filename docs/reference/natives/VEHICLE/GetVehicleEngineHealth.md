---
name: GetVehicleEngineHealth
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleEngineHealth

Returns the engine condition on a scale of 0 to 1, with 1 for a new engine.

```lua
GetVehicleEngineHealth(vehicle: Vehicle): number
```

## Parameters

- `vehicle` (Vehicle): Check that the vehicle exists before reading engine health.

## Returns

The health of the engine, from 0 to 1. Also 1 when the vehicle does not exist; 2 is possible when the engine has nothing to measure.

## Notes

Client only. A failed engine lookup can also give 1.0. Check that the vehicle exists before interpreting this value.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then print(GetVehicleEngineHealth(vehicle)) end
```

See also: SetVehicleEngineHealth, SetVehicleFixed
