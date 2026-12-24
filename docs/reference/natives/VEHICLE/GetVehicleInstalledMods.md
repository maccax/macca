---
name: GetVehicleInstalledMods
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleInstalledMods

Lists the parts a vehicle has now.

```lua
GetVehicleInstalledMods(vehicle: Vehicle): table
```

## Parameters

- `vehicle` (Vehicle): The vehicle, whose parts can be changed (IsVehicleModdable).

## Returns

- `mods` (table): The keys of the parts.

## Notes

Client only. Seen in game on 20/12/2026.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
for _, mod in ipairs(GetVehicleInstalledMods(car)) do print(GetVehicleModCategory(mod), mod) end
```

See also: GetVehicleModCategory, GetVehicleMod, RemoveVehicleMod
