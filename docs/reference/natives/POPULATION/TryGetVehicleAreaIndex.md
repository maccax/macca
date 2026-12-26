---
name: TryGetVehicleAreaIndex
kind: native
category: POPULATION
status: stable
confidence: strong
---

# TryGetVehicleAreaIndex

Looks for the vehicle's associated area. Writes an integer on success. The result may not be ready immediately.

```lua
TryGetVehicleAreaIndex(vehicleLive: Vehicle): (boolean, integer)
```

## Parameters

- `vehicleLive` (Vehicle): Valid loaded vehicle.

## Returns

- `result` (boolean): Looks for the vehicle's associated area. Writes an integer on success. The result may not be ready immediately.
- `areaResult` (integer): Four-byte result written on success. Keep the full integer.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, areaResult = TryGetVehicleAreaIndex(GetVehiclePedIsUsing(PlayerPedId()))
print(result, areaResult)
```
