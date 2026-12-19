---
name: SetSpecialAbilityMeter
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetSpecialAbilityMeter

Sets the fill level of a player ability meter. The fraction is clamped to 0-1.

```lua
SetSpecialAbilityMeter(playerPed: Ped, abilitySlot: integer, meterFraction: number): void
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `abilitySlot` (integer): Index of an ability attached to the player character. Slot 0 is attested. Examples: 0.
- `meterFraction` (number): Unitless fill fraction, 0.0 empty and 1.0 full.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetSpecialAbilityMeter(PlayerPedId(), 0, 1.0)
```

See also: GetAttributeRank
