---
name: IsSpecialAbilityEnabled
kind: native
category: PLAYER
status: stable
confidence: strong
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsSpecialAbilityEnabled(PlayerPedId(), 0))
```

See also: SpecialAbilitySetDisabled, IsSpecialAbilityActive, SetSpecialAbilityType, SpecialAbilitySetActivate
