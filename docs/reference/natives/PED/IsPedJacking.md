---
name: IsPedJacking
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedJacking

Checks whether the ped is taking a vehicle from its occupant.

```lua
IsPedJacking(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is taking a vehicle from its occupant, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
