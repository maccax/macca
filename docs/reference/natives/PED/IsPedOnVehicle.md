---
name: IsPedOnVehicle
kind: native
category: PED
status: experimental
confidence: probable
---

# IsPedOnVehicle

Checks whether the ped is on a vehicle.

```lua
IsPedOnVehicle(ped: Ped, vehicleFilter: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `vehicleFilter` (boolean): Additional vehicle filter switch. The effect of each state is unresolved. Observed values include false, true.

## Returns

true if the ped is on a vehicle, otherwise false.

## Notes

Experimental.

See also: IsPedInVehicle, IsPedOnSpecificVehicle
