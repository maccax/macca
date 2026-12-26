---
name: ResetSpecialAbilityModifier
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# ResetSpecialAbilityModifier

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resets one special ability modifier to one.

```lua
ResetSpecialAbilityModifier(playerPed: Ped, abilitySlot: integer, modifierIndex: integer): void
```

## Parameters

- `playerPed` (Ped): Player character to check or change.
- `abilitySlot` (integer): Ability slot, either 0 or 1.
- `modifierIndex` (integer): Modifier index from 0 through 2.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ResetSpecialAbilityModifier(playerPed, abilitySlot, modifierIndex)
```
