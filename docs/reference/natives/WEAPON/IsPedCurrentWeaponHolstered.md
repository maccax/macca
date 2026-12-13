---
name: IsPedCurrentWeaponHolstered
kind: native
category: WEAPON
status: experimental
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

Client only.

See also: HidePedWeapons, SetPedCurrentWeaponVisible, SetPedWeaponAttachPointVisibility
