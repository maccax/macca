---
name: GetCombatFloat
kind: native
category: PED
status: experimental
confidence: verified
---

# GetCombatFloat

Reads one floating-point combat parameter.

```lua
GetCombatFloat(ped: Ped, combatIndex: uint32): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `combatIndex` (uint32): Combat parameter index, 0 through 84 inclusive.

## Returns

One floating-point combat parameter.

## Notes

Client only.

See also: SetCombatFloat
