---
name: ResetAllVehicleDirt
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# ResetAllVehicleDirt

Removes accumulated dirt from the vehicle.

```lua
ResetAllVehicleDirt(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.

## Returns

No return value.

## Notes

Client only. Use SetVehicleDirtLevel for a specific dirt fraction.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then ResetAllVehicleDirt(vehicle) end
```

See also: SetVehicleDirtLevel, SetVehicleTintRgb
