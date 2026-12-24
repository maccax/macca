---
name: SetVehicleIndividualDoorsLocked
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleIndividualDoorsLocked

Applies a lock state to one door on the vehicle.

```lua
SetVehicleIndividualDoorsLocked(vehicle: Vehicle, doorIndex: integer, lockState: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `doorIndex` (integer): Index of a door fitted to this model. Available doors depend on the vehicle. Observed values include 5, 1, 3, 0, 2.
- `lockState` (integer): Door lock state code. The set of usable states can depend on the door. Observed values include 2, 1, 7, 5.

## Returns

No return value.

## Notes

Client only. Door indices 0, 1, 2, 3 and 5 are used. Lock states 1, 2, 5 and 7 are observed. The full state list is unknown. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleIndividualDoorsLocked(GetVehiclePedIsUsing(PlayerPedId()), 0, 2)
```

See also: SetVehicleDoorsLocked
