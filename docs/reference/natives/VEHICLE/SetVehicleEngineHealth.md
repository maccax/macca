---
name: SetVehicleEngineHealth
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# SetVehicleEngineHealth

Sets engine condition as a fraction of full health.

```lua
SetVehicleEngineHealth(vehicle: Vehicle, engineHealth: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `engineHealth` (number): Engine condition, 0.0 to 1.0. 1.0 is new.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then SetVehicleEngineHealth(vehicle, 1.0) end
```

See also: SetVehicleBodyHealth, GetVehicleEngineHealth
