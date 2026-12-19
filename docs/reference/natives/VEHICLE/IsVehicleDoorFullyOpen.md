---
name: IsVehicleDoorFullyOpen
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleDoorFullyOpen

Checks whether the selected vehicle door is fully open.

```lua
IsVehicleDoorFullyOpen(vehicle: Vehicle, doorIndex: integer): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `doorIndex` (integer): Index of a door fitted to this model. Available doors depend on the vehicle. Observed values include 1, 2, 3, 0, 5.

## Returns

true if the selected vehicle door is fully open, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleDoorFullyOpen(GetVehiclePedIsUsing(PlayerPedId()), 0))
```
