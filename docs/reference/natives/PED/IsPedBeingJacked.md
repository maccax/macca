---
name: IsPedBeingJacked
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedBeingJacked

Checks whether another ped is pulling this ped out of a vehicle.

```lua
IsPedBeingJacked(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if another ped is pulling this ped out of a vehicle, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
