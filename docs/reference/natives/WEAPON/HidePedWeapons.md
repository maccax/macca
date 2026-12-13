---
name: HidePedWeapons
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# HidePedWeapons

Changes the presentation state of the character’s weapons.

```lua
HidePedWeapons(ped: Ped, visibilityMode: boolean): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `visibilityMode` (boolean): Selects one of two weapon presentation states. Both values occur. Which state hides the weapon needs a visual check.

## Returns

No return value.

## Notes

Experimental client call. The middle slot of the native contract is supplied automatically. The game ignores the value in this position, including 0, 2 and 3.

See also: SetPedCurrentWeaponVisible, SetPedWeaponAttachPointVisibility, IsPedCurrentWeaponHolstered
