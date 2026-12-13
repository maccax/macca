---
name: SetVehicleBodyHealth
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# SetVehicleBodyHealth

Sets bodywork condition as a fraction of full health.

```lua
SetVehicleBodyHealth(vehicle: Vehicle, bodyHealth: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `bodyHealth` (number): Bodywork condition, 0.0 to 1.0. 1.0 is new.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleBodyHealth(vehicle, 1.0) end
```

See also: SetVehicleFixed, SetVehicleEngineHealth
