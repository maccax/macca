---
name: ResetSpecialAbilityModifiers
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ResetSpecialAbilityModifiers

Resets all three special ability modifiers to one.

```lua
ResetSpecialAbilityModifiers(playerPed: Ped, abilitySlot: integer): void
```

## Parameters

- `playerPed` (Ped): Player character to check or change.
- `abilitySlot` (integer): Ability slot, either 0 or 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetSpecialAbilityModifiers(PlayerPedId(), 0)
```
