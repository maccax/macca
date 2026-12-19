---
name: IsPedCurrentWeaponHolstered
kind: native
category: WEAPON
status: stable
confidence: strong
---

# IsPedCurrentWeaponHolstered

Checks whether the current primary weapon is holstered.

```lua
IsPedCurrentWeaponHolstered(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.

## Returns

true when the primary weapon's holstered flag is set.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedCurrentWeaponHolstered(PlayerPedId()))
```

See also: HidePedWeapons, SetPedCurrentWeaponVisible, SetPedWeaponAttachPointVisibility
