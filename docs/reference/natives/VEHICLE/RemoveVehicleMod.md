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
- `mod` (Hash): The part: its name, for example rim_street_003, or its key, as GetVehicleMod returns it.

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026 in a workshop. Give the part, not its category (the previous game takes the category). Parts that depend on it can go too. The change shows a little later. On a vehicle that is not complete yet, nothing happens.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
local livery = GetVehicleMod(car, 'livery')
if livery ~= 0 and livery ~= -1 then RemoveVehicleMod(car, livery) end
```

See also: GetVehicleMod, SetVehicleMod
