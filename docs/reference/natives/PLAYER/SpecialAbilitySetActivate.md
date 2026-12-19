---
name: SpecialAbilitySetActivate
kind: native
category: PLAYER
status: stable
confidence: strong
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SpecialAbilitySetActivate(PlayerPedId(), 0)
```

See also: SpecialAbilitySetDisabled, IsSpecialAbilityActive, SetSpecialAbilityType, IsSpecialAbilityEnabled
