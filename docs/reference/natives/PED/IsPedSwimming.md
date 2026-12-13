---
name: IsPedSwimming
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedSwimming

Checks whether the ped is swimming.

```lua
IsPedSwimming(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is swimming, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
