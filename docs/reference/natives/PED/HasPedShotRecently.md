---
name: HasPedShotRecently
kind: native
category: PED
status: experimental
confidence: probable
---

# HasPedShotRecently

Checks whether the ped fired during a time window.

```lua
HasPedShotRecently(ped: Ped, timeWindow: number): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `timeWindow` (number): Look-back interval in seconds. The elapsed time must be strictly less than this window.

## Returns

true if the ped fired during a time window, otherwise false.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
