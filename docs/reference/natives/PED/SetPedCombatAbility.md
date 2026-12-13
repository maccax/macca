---
name: SetPedCombatAbility
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedCombatAbility

Selects the ped's combat ability level.

```lua
SetPedCombatAbility(ped: Ped, abilityLevel: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `abilityLevel` (integer): Combat ability category. Observed values include 2.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
