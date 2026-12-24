---
name: GetVehicleModCategories
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleModCategories

Lists the categories of parts that a vehicle can receive: bumpers, rims, paints, tints...

```lua
GetVehicleModCategories(vehicle: Vehicle): Hash[]
```

## Parameters

- `vehicle` (Vehicle): The vehicle, whose parts can be changed (IsVehicleModdable).

## Returns

- `categories` (Hash[]): The keys of the categories, sorted by nothing in particular.

## Notes

Client only. Seen in game on 20/12/2026. A category can be empty. The names of the categories are in [vehicle-parts.md](../../vehicle-parts.md).

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
for _, category in ipairs(GetVehicleModCategories(car)) do
    print(category, #GetVehicleModsByCategory(car, category))
end
```

See also: GetVehicleModsByCategory, GetVehicleMod, SetVehicleMod
