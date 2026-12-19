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
- `category` (Hash): Category of the part (rims, hood, exhaust...).

## Returns

Key of the part, 0 when there is none in this category, -1 when the vehicle does not exist.

## Notes

Client only. Seen in game on 18/12/2026 in a workshop. Unlike the previous game, the category and the part are hashes, not indexes.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
local category = 0x00000000 -- the category to read
print(GetVehicleMod(car, category))
```

See also: SetVehicleMod, RemoveVehicleMod, GetVehicleModKit
