---
name: SetVehicleDoorBroken
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleDoorBroken

Marks one vehicle door as broken.

```lua
SetVehicleDoorBroken(vehicle: Vehicle, doorIndex: integer, detach: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `doorIndex` (integer): Index of a door fitted to this model. Available doors depend on the vehicle.
- `detach` (boolean): Requests removal of the broken door. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleDoorBroken(GetVehiclePedIsUsing(PlayerPedId()), 0, true)
```
