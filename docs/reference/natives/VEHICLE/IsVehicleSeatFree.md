---
name: IsVehicleSeatFree
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleSeatFree

Checks whether the requested seat is available.

```lua
IsVehicleSeatFree(vehicle: Vehicle, seatIndex: integer): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `seatIndex` (integer): Seat relative to the driver. -1 selects the driver and 0 the first passenger. Available seats depend on the model. Observed values include -2, 4, 0.

## Returns

true if the requested seat is available, otherwise false.

## Notes

Client only. Seat -1 is the driver and 0 is the first passenger. Index -2 searches for an available passenger seat. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleSeatFree(GetVehiclePedIsUsing(PlayerPedId()), 0))
```

See also: GetPedInVehicleSeat, GetVehicleMaxNumberOfPassengers
