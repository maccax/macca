---
name: IsPedJumping
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedJumping

Checks whether the ped is jumping.

```lua
IsPedJumping(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is jumping, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
