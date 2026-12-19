---
name: SetPedCombatStyleMod
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedCombatStyleMod

Applies a timed modifier to the ped's combat style.

```lua
SetPedCombatStyleMod(ped: Ped, styleModHash: Hash, duration: number = -1): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `styleModHash` (Hash): Identifier of a combat-style modifier. Observed values include 0x64F125F6, 0x8DF59D30, 0xFC4480F2, 0xCD4C37E0.
- `duration` (number): Duration in seconds, converted to milliseconds. Nonpositive values give a zero timer. Observed values include -1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedCombatStyleMod(PlayerPedId(), styleModHash)
```

See also: ClearPedCombatStyle, ClearPedCombatStyleMod, SetPedCombatStyle
