---
name: SetPedIntoVehicle
kind: native
category: PED
status: experimental
confidence: verified
---

# SetPedIntoVehicle

Places a ped into a specified vehicle seat.

```lua
SetPedIntoVehicle(ped: Ped, vehicle: Vehicle, seatIndex: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle being tested or entered. Use a current vehicle handle.
- `seatIndex` (integer): −1 selects the driver. Passenger slots start at 0. −2 also occurs, but its selection rule is unresolved. Observed values include 0, 1, 2, 3, -1, -2.

## Returns

No return value.

## Notes

Client only.

See also: IsPedInVehicle, IsPedInAnyVehicle, GetSeatPedIsUsing, GetVehiclePedIsEntering, IsPedSittingInVehicle
