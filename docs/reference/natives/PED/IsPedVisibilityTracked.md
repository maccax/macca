---
name: IsPedVisibilityTracked
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedVisibilityTracked

Checks whether visibility tracking is active for the ped.

```lua
IsPedVisibilityTracked(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if visibility tracking is active for the ped, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
