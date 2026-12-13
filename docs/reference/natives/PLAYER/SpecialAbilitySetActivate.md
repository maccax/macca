---
name: SpecialAbilitySetActivate
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# SpecialAbilitySetActivate

Requests activation of the selected special ability.

```lua
SpecialAbilitySetActivate(playerPed: Ped, abilitySlot: integer): void
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().
- `abilitySlot` (integer): Index of a special-ability slot on the player ped. Only use a known slot.

## Returns

No return value.

## Notes

Experimental.

See also: SpecialAbilitySetDisabled, IsSpecialAbilityActive, SetSpecialAbilityType, IsSpecialAbilityEnabled
