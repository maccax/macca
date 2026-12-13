---
name: IsPedOnFoot
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedOnFoot

Checks whether the ped is on foot.

```lua
IsPedOnFoot(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is on foot, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
