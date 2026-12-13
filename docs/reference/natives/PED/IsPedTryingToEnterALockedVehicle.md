---
name: IsPedTryingToEnterALockedVehicle
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedTryingToEnterALockedVehicle

Checks whether the ped is trying to enter a locked vehicle.

```lua
IsPedTryingToEnterALockedVehicle(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is trying to enter a locked vehicle, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
