---
name: IsPedMale
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedMale

Checks whether the game classifies the ped as male.

```lua
IsPedMale(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the game classifies the ped as male, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
