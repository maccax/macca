---
name: ResetSpecialAbilityModifiers
kind: native
category: PLAYER
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
ResetSpecialAbilityModifiers(playerPed, abilitySlot)
```
