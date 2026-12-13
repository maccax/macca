---
name: GetIsVehicleEngineRunning
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetIsVehicleEngineRunning

Checks whether the vehicle engine is running.

```lua
GetIsVehicleEngineRunning(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.

## Returns

true if the vehicle engine is running, otherwise false.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then print(GetIsVehicleEngineRunning(vehicle)) end
```

See also: SetVehicleEngineOn, SetVehicleEngineCanDegrade
