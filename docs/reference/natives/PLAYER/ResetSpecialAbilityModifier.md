---
name: ResetSpecialAbilityModifier
kind: native
category: PLAYER
status: stable
confidence: strong
---

# ResetSpecialAbilityModifier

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetSpecialAbilityModifier(PlayerPedId(), 0, 0)
```
