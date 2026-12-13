---
name: IsPedSittingInVehicle
kind: native
category: PED
status: experimental
confidence: verified
---

# IsPedSittingInVehicle

Checks whether the ped is seated in the specified vehicle.

```lua
IsPedSittingInVehicle(ped: Ped, vehicle: Vehicle): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle being tested or entered. Use a current vehicle handle.

## Returns

true if the ped is seated in the specified vehicle, otherwise false.

## Notes

Client only.

See also: IsPedInVehicle, IsPedInAnyVehicle, GetSeatPedIsUsing, SetPedIntoVehicle, GetVehiclePedIsEntering
