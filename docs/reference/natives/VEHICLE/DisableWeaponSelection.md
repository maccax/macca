---
name: DisableWeaponSelection
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# DisableWeaponSelection

Disables weapon selection for the ped with additional restrictions.

```lua
DisableWeaponSelection(ped: Ped, selectionOption: boolean = false, options: uint32 = 0): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `selectionOption` (boolean): Option for the disable request. Its effect is not confirmed yet.
- `options` (uint32): Restriction flags. Start with zero.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DisableWeaponSelection(PlayerPedId(), true, 0)
```
