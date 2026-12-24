---
name: GetVehicleWeaponsForPed
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleWeaponsForPed

Fills a collection of keys based on the seat occupied by the ped in the vehicle.

```lua
GetVehicleWeaponsForPed(vehicle: Vehicle, ped: Ped): (boolean, table)
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `ped` (Ped): Ped whose component is accessed.

## Returns

- `any` (boolean): True when the list is not empty.
- `list` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local any, weapons = GetVehicleWeaponsForPed(GetVehiclePedIsUsing(PlayerPedId()), PlayerPedId())
if any then for _, weapon in ipairs(weapons) do print(weapon) end end
```
