---
name: ClearPedCombatStyle
kind: native
category: PED
status: experimental
confidence: probable
---

# ClearPedCombatStyle

Clears a combat style from the ped.

```lua
ClearPedCombatStyle(ped: Ped, styleSlot: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `styleSlot` (integer): Selector for the combat style. The slot meanings remain unconfirmed. Observed values include 1, 2.

## Returns

No return value.

## Notes

Experimental.

See also: SetPedCombatStyleMod, ClearPedCombatStyleMod, SetPedCombatStyle
