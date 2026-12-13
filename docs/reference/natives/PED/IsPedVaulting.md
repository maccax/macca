---
name: IsPedVaulting
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedVaulting

Checks whether the ped is vaulting an obstacle.

```lua
IsPedVaulting(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is vaulting an obstacle, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
