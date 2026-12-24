---
name: SetPedCurrentWeaponVisible
kind: native
category: WEAPON
status: stable
confidence: strong
---

# SetPedCurrentWeaponVisible

Shows or hides the current weapon and controls how hiding updates its slots.

```lua
SetPedCurrentWeaponVisible(ped: Ped, visible: boolean, forceHidePath: boolean, saveClip: boolean): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `visible` (boolean): true requests a visible weapon, false requests a hidden weapon.
- `forceHidePath` (boolean): When hiding, true forces the slot update path even if a weapon object already exists.
- `saveClip` (boolean): When hiding through the slot update path, true attempts to save the clip count to the inventory instance.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
SetPedCurrentWeaponVisible(PlayerPedId(), true, true, true)
```

See also: HidePedWeapons, SetPedWeaponAttachPointVisibility, IsPedCurrentWeaponHolstered
