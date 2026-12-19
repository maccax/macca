---
name: GetLastPedInVehicleSeat
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetLastPedInVehicleSeat

Returns the ped that last occupied a seat.

```lua
GetLastPedInVehicleSeat(vehicle: Vehicle, seatIndex: integer): Ped
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `seatIndex` (integer): Seat relative to the driver. -1 selects the driver and 0 the first passenger. Available seats depend on the model. Observed values include -1.

## Returns

The ped that last occupied a seat.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetLastPedInVehicleSeat(GetVehiclePedIsUsing(PlayerPedId()), 0))
```
