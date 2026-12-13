---
name: IsPedInMeleeCombat
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedInMeleeCombat

Checks whether the ped is in melee combat.

```lua
IsPedInMeleeCombat(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is in melee combat, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
