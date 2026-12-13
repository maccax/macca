---
name: SetSpecialAbilityMeter
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetSpecialAbilityMeter

Sets the fill level of a player ability meter. The fraction is clamped to 0 to 1.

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

Client only.

See also: GetAttributeRank
