---
name: IsPedInNavigableWater
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedInNavigableWater

Checks whether the ped is in navigable water.

```lua
IsPedInNavigableWater(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is in navigable water, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
