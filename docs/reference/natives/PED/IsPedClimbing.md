---
name: IsPedClimbing
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedClimbing

Checks whether the ped is climbing.

```lua
IsPedClimbing(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is climbing, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
