---
name: IsPedFallingOver
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedFallingOver

Checks whether the ped is toppling over.

```lua
IsPedFallingOver(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is toppling over, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
