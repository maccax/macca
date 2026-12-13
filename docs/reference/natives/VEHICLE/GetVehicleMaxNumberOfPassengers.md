---
name: GetVehicleMaxNumberOfPassengers
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleMaxNumberOfPassengers

Returns the number of passenger seats, excluding the driver.

```lua
GetVehicleMaxNumberOfPassengers(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.

## Returns

The number of passenger seats, excluding the driver.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then print(GetVehicleMaxNumberOfPassengers(vehicle)) end
```

See also: GetVehiclePedIsUsing, GetPedInVehicleSeat
