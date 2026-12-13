---
name: IsPedOnSpecificVehicle
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedOnSpecificVehicle

Checks whether the ped is on the specified vehicle.

```lua
IsPedOnSpecificVehicle(ped: Ped, vehicle: Vehicle): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle being tested or entered. Use a current vehicle handle.

## Returns

true if the ped is on the specified vehicle, otherwise false.

## Notes

Client only.

See also: IsPedInVehicle, IsPedOnVehicle
