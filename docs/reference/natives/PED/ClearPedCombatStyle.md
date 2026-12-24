---
name: ClearPedCombatStyle
kind: native
category: PED
status: stable
confidence: verified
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPedCombatStyle(PlayerPedId(), 1)
```

See also: SetPedCombatStyleMod, ClearPedCombatStyleMod, SetPedCombatStyle
