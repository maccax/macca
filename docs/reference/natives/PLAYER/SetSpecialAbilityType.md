---
name: SetSpecialAbilityType
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# SetSpecialAbilityType

Selects a special-ability type for the player ped.

```lua
SetSpecialAbilityType(playerPed: Ped, abilityType: integer, abilitySlot: integer): void
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().
- `abilityType` (integer): Identifier of a special-ability type. Observed values include 2, 9.
- `abilitySlot` (integer): Index of a special-ability slot on the player ped. Only use a known slot. Observed values include 0, 1.

## Returns

No return value.

## Notes

Experimental.

See also: SpecialAbilitySetDisabled, IsSpecialAbilityActive, IsSpecialAbilityEnabled, SpecialAbilitySetActivate
