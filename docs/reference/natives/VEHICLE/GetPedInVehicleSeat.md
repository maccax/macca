---
name: GetPedInVehicleSeat
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetPedInVehicleSeat

Returns the ped occupying the selected seat, or 0 if it is empty.

```lua
GetPedInVehicleSeat(vehicle: Vehicle, seatIndex: integer): Ped
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `seatIndex` (integer): Seat number. -1 selects the driver, passenger indices start at 0.

## Returns

The ped occupying the selected seat, or 0 if it is empty.

## Notes

Client and server.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then print(GetPedInVehicleSeat(car, -1)) end
```

See also: GetVehicleMaxNumberOfPassengers, CreateVehicle (native)
