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
GetVehicleWeaponsForPed(vehicle: Vehicle, ped: Ped, result: int64): (boolean, int64)
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `ped` (Ped): Ped whose component is accessed.
- `result` (int64): Initialized managed collection reference that can be reused or replaced.

## Returns

- `result` (boolean): result
- `result` (int64): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, result = GetVehicleWeaponsForPed(GetVehiclePedIsUsing(PlayerPedId()), PlayerPedId(), 0)
print(result, result)
```
