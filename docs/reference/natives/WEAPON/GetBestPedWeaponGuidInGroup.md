---
name: GetBestPedWeaponGuidInGroup
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetBestPedWeaponGuidInGroup

Writes the inventory ID of the best weapon in the group. Leaves it untouched on failure.

```lua
GetBestPedWeaponGuidInGroup(ped: Ped, group: Hash, ignoreEmptyAmmo: boolean, selectionMode: boolean): bytes[16]
```

## Parameters

- `ped` (Ped): Handle of an existing ped.
- `group` (Hash): Weapon group hash.
- `ignoreEmptyAmmo` (boolean): True to allow selection even when the ammo reserve is empty.
- `selectionMode` (boolean): True selects mode one, false selects mode two.

## Returns

The inventory ID of the group's best weapon, unchanged on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetBestPedWeaponGuidInGroup(PlayerPedId(), group, true, true))
```
