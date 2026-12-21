---
name: GetVehicleIndividualDoorLockStatus
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleIndividualDoorLockStatus

Returns the lock status of this door, or zero if it cannot be found.

```lua
GetVehicleIndividualDoorLockStatus(vehicle: Vehicle, doorIndex: integer): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `doorIndex` (integer): Door ID supported by this vehicle.

## Returns

Returns the lock status of this door, or zero if it cannot be found.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleIndividualDoorLockStatus(GetVehiclePedIsUsing(PlayerPedId()), 0))
```
