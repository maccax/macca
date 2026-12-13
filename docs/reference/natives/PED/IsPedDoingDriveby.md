---
name: IsPedDoingDriveby
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedDoingDriveby

Checks whether the ped is shooting from a vehicle.

```lua
IsPedDoingDriveby(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is shooting from a vehicle, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
