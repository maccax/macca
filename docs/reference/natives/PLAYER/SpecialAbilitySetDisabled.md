---
name: SpecialAbilitySetDisabled
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SpecialAbilitySetDisabled

Sets the disabled state of a special-ability slot on the player ped.

```lua
SpecialAbilitySetDisabled(playerPed: Ped, abilitySlot: integer, disabled: boolean = true): void
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().
- `abilitySlot` (integer): Special-ability slot on the player ped. Slots 0 and 1 occur. Other slots require validation. Observed values include 0, 1.
- `disabled` (boolean): true disables the selected feature. false releases that disable state. Observed values include true.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SpecialAbilitySetDisabled(PlayerPedId(), 0)
```

See also: IsSpecialAbilityActive, SetSpecialAbilityType, IsSpecialAbilityEnabled, SpecialAbilitySetActivate
