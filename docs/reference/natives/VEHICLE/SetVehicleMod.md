---
name: SetVehicleMod
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleMod

Fits a part to a vehicle: rims, bodywork, paint, livery, nitrous...

```lua
SetVehicleMod(vehicle: Vehicle, mod: Hash): void
```

## Parameters

- `vehicle` (Vehicle): Number of the vehicle.
- `mod` (Hash): The part: its name, for example rim_street_003, or its key, as GetVehicleMod returns it.

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026 in a workshop. The key says its category by itself: the part of that category is replaced. The part shows a little later, not on the same frame. On a vehicle that is not complete yet, nothing happens. The last part asked for in a frame is the one fitted.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
local old = GetVehicleMod(car, 'rims')
if old ~= 0 and old ~= -1 then RemoveVehicleMod(car, old) end
SetVehicleMod(car, 'rim_street_003')
```

See also: GetVehicleMod, RemoveVehicleMod, GetVehicleModKit
