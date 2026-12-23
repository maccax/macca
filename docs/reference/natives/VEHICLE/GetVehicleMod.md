---
name: GetVehicleMod
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleMod

Returns the part a vehicle has in a category.

```lua
GetVehicleMod(vehicle: Vehicle, category: Hash): Hash
```

## Parameters

- `vehicle` (Vehicle): Number of the vehicle.
- `category` (Hash): Category of the part, by its name: rims, livery, bonnet, boot, bumper_f, bumper_r, exhaust, engine, brakes, paint1_colour, light_tint_front...

## Returns

Key of the part, 0 when there is none in this category, -1 when the vehicle does not exist.

## Notes

Client only. Seen in game on 18/12/2026 in a workshop. Unlike the previous game, the category and the part are hashes, not indexes. The names of the categories are in [vehicle-parts.md](../../vehicle-parts.md).

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
print(GetVehicleMod(car, 'rims'))
```

See also: SetVehicleMod, RemoveVehicleMod, GetVehicleModKit
