---
name: IsSpecialAbilityActive
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsSpecialAbilityActive

Checks whether the selected special ability is active.

```lua
IsSpecialAbilityActive(playerPed: Ped, abilitySlot: integer): boolean
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().
- `abilitySlot` (integer): Index of a special-ability slot on the player ped. Only use a known slot. Observed values include 0, 1.

## Returns

true if the selected special ability is active, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsSpecialAbilityActive(PlayerPedId(), 0))
```

See also: SpecialAbilitySetDisabled, SetSpecialAbilityType, IsSpecialAbilityEnabled, SpecialAbilitySetActivate
