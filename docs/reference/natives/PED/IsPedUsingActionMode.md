---
name: IsPedUsingActionMode
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedUsingActionMode

Checks whether the ped is using action movement mode.

```lua
IsPedUsingActionMode(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is using action movement mode, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
