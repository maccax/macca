---
name: HidePedWeapons
kind: native
category: WEAPON
status: stable
confidence: verified
---

# HidePedWeapons

Changes the presentation state of the character's weapons.

```lua
HidePedWeapons(ped: Ped, visibilityMode: boolean): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `visibilityMode` (boolean): Selects one of two weapon presentation states. Both values occur. Which state hides the weapon needs a visual check.

## Returns

No return value.

## Notes

Client only. The middle slot of the native contract is supplied automatically. The game ignores the value in this position, including 0, 2 and 3. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
HidePedWeapons(PlayerPedId(), true)
```

See also: SetPedCurrentWeaponVisible, SetPedWeaponAttachPointVisibility, IsPedCurrentWeaponHolstered
