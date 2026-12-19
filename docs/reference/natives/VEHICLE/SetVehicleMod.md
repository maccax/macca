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
- `mod` (Hash): Key of the part, as GetVehicleMod returns it.

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026 in a workshop. The key says its category by itself: the part of that category is replaced. The part shows a little later, not on the same frame. On a vehicle that is not complete yet, nothing happens.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
local category, new = 0x00000000, 0x00000000 -- the category, the part
local old = GetVehicleMod(car, category)
if old ~= 0 then RemoveVehicleMod(car, old) end
SetVehicleMod(car, new)
```

See also: GetVehicleMod, RemoveVehicleMod, GetVehicleModKit
