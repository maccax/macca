---
name: GetIsDoorValid
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetIsDoorValid

Checks whether the vehicle has an entry for the requested door.

```lua
GetIsDoorValid(vehicle: Vehicle, doorId: integer): boolean
```

## Parameters

- `vehicle` (Vehicle): Current vehicle handle.
- `doorId` (integer): Door identifier to look up on the vehicle.

## Returns

The outcome of the test described here.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetIsDoorValid(GetVehiclePedIsUsing(PlayerPedId()), 0))
```

See also: GetVehicleModelNumberOfSeats, GetVehicleDoorAngleRatio, SetVehicleDoorsShut
