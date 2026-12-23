---
name: GetVehicleModsByCategory
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleModsByCategory

Lists the parts of a category that fit a vehicle.

```lua
GetVehicleModsByCategory(vehicle: Vehicle, category: Hash): Hash[]
```

## Parameters

- `vehicle` (Vehicle): The vehicle, whose parts can be changed (IsVehicleModdable).
- `category` (Hash): The category, by its name, for example paint1_colour or rims, or by its key.

## Returns

- `mods` (Hash[]): The keys of the parts. Empty when the vehicle has none in this category.

## Notes

Client only. Seen in game on 20/12/2026. The names of the categories are in [vehicle-parts.md](../../vehicle-parts.md).

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
local rims = GetVehicleModsByCategory(car, 'rims')
if rims[1] then SetVehicleMod(car, rims[math.random(#rims)]) end
```

See also: GetVehicleModCategories, SetVehicleMod, GetVehicleModItem
