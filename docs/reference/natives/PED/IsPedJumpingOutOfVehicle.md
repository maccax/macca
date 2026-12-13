---
name: IsPedJumpingOutOfVehicle
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedJumpingOutOfVehicle

Checks whether the ped is jumping out of a vehicle.

```lua
IsPedJumpingOutOfVehicle(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is jumping out of a vehicle, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
