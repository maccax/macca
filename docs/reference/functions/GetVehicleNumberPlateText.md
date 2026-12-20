---
name: GetVehicleNumberPlateText
kind: function
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleNumberPlateText

Reads the plate of a vehicle.

```lua
GetVehicleNumberPlateText(vehicle: Vehicle): string
```

## Parameters

- `vehicle` (Vehicle): The vehicle.

## Returns

The plate, without the spaces around it.

## Notes

Client and server. The server only knows the plates a script wrote: an empty text otherwise. Seen in game on 20/12/2026.

## Example

```lua
local vehicle = GetVehiclePedIsUsing(PlayerPedId())
SetVehicleNumberPlateText(vehicle, 'MACCA 1')
print(GetVehicleNumberPlateText(vehicle))
```

See also: SetVehicleNumberPlateText
