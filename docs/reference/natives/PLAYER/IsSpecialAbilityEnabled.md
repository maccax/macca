---
name: IsSpecialAbilityEnabled
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# IsSpecialAbilityEnabled

Checks whether the selected special-ability slot is enabled.

```lua
IsSpecialAbilityEnabled(playerPed: Ped, abilitySlot: integer): boolean
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().
- `abilitySlot` (integer): Index of a special-ability slot on the player ped. Only use a known slot.

## Returns

true if the selected special-ability slot is enabled, otherwise false.

## Notes

Experimental.

See also: SpecialAbilitySetDisabled, IsSpecialAbilityActive, SetSpecialAbilityType, SpecialAbilitySetActivate
