---
name: GetBestPedWeaponGuidInGroup
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# GetBestPedWeaponGuidInGroup

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Writes the inventory ID of the best weapon in the group. Leaves it untouched on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetBestPedWeaponGuidInGroup(ped, group, ignoreEmptyAmmo, selectionMode)
```
