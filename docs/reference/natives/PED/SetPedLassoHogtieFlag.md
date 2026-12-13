---
name: SetPedLassoHogtieFlag
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedLassoHogtieFlag

Changes a lasso restraint flag on the ped.

```lua
SetPedLassoHogtieFlag(ped: Ped, flagIndex: uint32, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `flagIndex` (uint32): Index of a lasso restraint bit. A valid index range has not been established for this flag bank.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
