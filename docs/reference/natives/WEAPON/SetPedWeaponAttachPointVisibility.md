---
name: SetPedWeaponAttachPointVisibility
kind: native
category: WEAPON
status: stable
confidence: strong
---

# SetPedWeaponAttachPointVisibility

Changes weapon visibility at one attachment point.

```lua
SetPedWeaponAttachPointVisibility(ped: Ped, attachPoint: integer, visible: boolean): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `attachPoint` (integer): Attachment index, 0 through 17. An empty slot has no weapon. Slot 0 is the primary slot.
- `visible` (boolean): true requests a visible weapon, false requests a hidden weapon.

## Returns

No return value.

## Notes

Client only. Attachment point 14 is used with both visibility settings. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedWeaponAttachPointVisibility(PlayerPedId(), 0, true)
```

See also: HidePedWeapons, SetPedCurrentWeaponVisible, IsPedCurrentWeaponHolstered
