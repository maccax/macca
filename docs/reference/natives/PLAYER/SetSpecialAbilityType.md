---
name: SetSpecialAbilityType
kind: native
category: PLAYER
status: stable
confidence: verified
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetSpecialAbilityType(PlayerPedId(), 2, 0)
```

See also: SpecialAbilitySetDisabled, IsSpecialAbilityActive, IsSpecialAbilityEnabled, SpecialAbilitySetActivate
