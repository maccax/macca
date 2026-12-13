---
name: WasPedSkeletonUpdated
kind: native
category: PED
status: experimental
confidence: strong
---

# WasPedSkeletonUpdated

Checks whether the ped's skeleton was updated.

```lua
WasPedSkeletonUpdated(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped's skeleton was updated, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
