---
name: RemoveVehicleMod
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# RemoveVehicleMod

Removes a part from a vehicle.

```lua
RemoveVehicleMod(vehicle: Vehicle, mod: Hash): void
```

## Parameters

- `vehicle` (Vehicle): Number of the vehicle.
- `mod` (Hash): Key of the part, as GetVehicleMod returns it.

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026 in a workshop. Give the key of the part, not its category (the previous game takes the category). Parts that depend on it can go too. The change shows a little later. On a vehicle that is not complete yet, nothing happens.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
local part = GetVehicleMod(car, 0x00000000) -- the category
if part ~= 0 and part ~= -1 then RemoveVehicleMod(car, part) end
```

See also: GetVehicleMod, SetVehicleMod
