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
GetVehicleModsByCategory(vehicle: Vehicle, category: uint32): table
```

## Parameters

- `vehicle` (Vehicle): The vehicle, whose parts can be changed (IsVehicleModdable).
- `category` (uint32): The key of the category.

## Returns

- `mods` (table): The keys of the parts.

## Notes

Client only. Seen in game on 20/12/2026.

## Example

```lua
local mods = GetVehicleModsByCategory(vehicle, category)
if mods[1] then SetVehicleMod(vehicle, mods[1]) end
```

See also: GetVehicleModCategories, SetVehicleMod, GetVehicleModItem
