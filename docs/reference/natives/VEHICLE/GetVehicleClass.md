---
name: GetVehicleClass
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleClass

Returns the vehicle class from 0 to 31. Zero can also indicate failure.

```lua
GetVehicleClass(vehicle: Vehicle): uint32
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

The class: 0 compacts, 1 sedans, 2 SUVs, 3 coupes, 4 muscle cars, 5 sports classics, 6 sports cars, 7 super cars, 8 motorcycles, 9 off-road, 10 industrial, 11 utility, 12 vans, 13 cycles, 14 boats, 15 helicopters, 16 planes, 17 service, 18 emergency, 19 military, 20 commercial, 21 trains, 28 bison1800, 29 pickups.

## Notes

Client only. Checked in game on 26/12/2026, on 69 vehicles, three of each family.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 and GetVehicleClass(car) == 18 then print('an emergency vehicle') end
```

See also: IsThisModelACar, IsThisModelAHeli
