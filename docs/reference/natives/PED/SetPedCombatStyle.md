---
name: SetPedCombatStyle
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedCombatStyle

Applies a combat style with a slot and duration.

```lua
SetPedCombatStyle(ped: Ped, styleHash: Hash, styleSlot: integer, duration: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `styleHash` (Hash): Identifier of the requested style definition. Observed values include 0x33938905, 0x51EBA42F, 0x93E7E443.
- `styleSlot` (integer): Selector for the combat style. The slot meanings remain unconfirmed. Observed values include 1.
- `duration` (number): Duration in seconds, converted to milliseconds. Nonpositive values give a zero timer. Observed values include -1.

## Returns

No return value.

## Notes

Experimental.

See also: SetPedCombatStyleMod, ClearPedCombatStyle, ClearPedCombatStyleMod
