---
name: IsPedReloading
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedReloading

Checks whether the ped is reloading.

```lua
IsPedReloading(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is reloading, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
