---
name: SetPedCombatStyleMod
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedCombatStyleMod

Applies a timed modifier to the ped’s combat style.

```lua
SetPedCombatStyleMod(ped: Ped, styleModHash: Hash, duration: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `styleModHash` (Hash): Identifier of a combat-style modifier. Observed values include 0x64F125F6, 0x8DF59D30, 0xFC4480F2, 0xCD4C37E0.
- `duration` (number): Duration in seconds, converted to milliseconds. Nonpositive values give a zero timer. Observed values include -1.

## Returns

No return value.

## Notes

Experimental.

See also: ClearPedCombatStyle, ClearPedCombatStyleMod, SetPedCombatStyle
