---
name: ClearPedCombatStyleMod
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearPedCombatStyleMod

Clears a specific combat-style modifier.

```lua
ClearPedCombatStyleMod(ped: Ped, styleModHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `styleModHash` (Hash): Identifier of a combat-style modifier. Observed values include 0x64F125F6, 0x8DF59D30, 0xCD4C37E0.

## Returns

No return value.

## Notes

Client only.

See also: SetPedCombatStyleMod, ClearPedCombatStyle, SetPedCombatStyle
