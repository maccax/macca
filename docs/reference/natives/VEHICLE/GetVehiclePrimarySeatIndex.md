---
name: GetVehiclePrimarySeatIndex
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehiclePrimarySeatIndex

Returns the index of the vehicle's primary seat.

```lua
GetVehiclePrimarySeatIndex(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.

## Returns

The index of the vehicle's primary seat.

## Notes

Client only.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
if vehicle ~= 0 then print(GetVehiclePrimarySeatIndex(vehicle)) end
```

See also: CreateVehicle (native), GetVehicleAvailableSeatCount
