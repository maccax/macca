---
name: SetPedCombatStyle
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedCombatStyle

Applies a combat style with a slot and duration.

```lua
SetPedCombatStyle(ped: Ped, styleHash: Hash, styleSlot: integer = 1, duration: number = -1): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `styleHash` (Hash): Identifier of the requested style definition. Observed values include 0x33938905, 0x51EBA42F, 0x93E7E443.
- `styleSlot` (integer): Selector for the combat style. The slot meanings remain unconfirmed. Observed values include 1.
- `duration` (number): Duration in seconds, converted to milliseconds. Nonpositive values give a zero timer. Observed values include -1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedCombatStyle(PlayerPedId(), styleHash)
```

See also: SetPedCombatStyleMod, ClearPedCombatStyle, ClearPedCombatStyleMod
