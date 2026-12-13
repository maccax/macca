---
name: GetVehicleAvailableSeatCount
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleAvailableSeatCount

Returns the number of eligible vehicle seats under the selected occupancy rule.

```lua
GetVehicleAvailableSeatCount(vehicle: Vehicle, includeOccupied: boolean): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `includeOccupied` (boolean): true includes eligible occupied seats, false counts only eligible free seats.

## Returns

The number of eligible vehicle seats under the selected occupancy rule.

## Notes

Client only.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then print(GetVehicleAvailableSeatCount(car, false)) end
```

See also: GetPedInVehicleSeat, GetVehicleMaxNumberOfPassengers
