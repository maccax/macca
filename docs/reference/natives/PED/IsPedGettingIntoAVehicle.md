---
name: IsPedGettingIntoAVehicle
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedGettingIntoAVehicle

Checks whether the ped is getting into a vehicle.

```lua
IsPedGettingIntoAVehicle(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is getting into a vehicle, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
