---
name: GetPedWeaponGuidExcludingCurrent
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# GetPedWeaponGuidExcludingCurrent

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Finds another weapon for the ped and writes its inventory ID if it passes the filters.

```lua
GetPedWeaponGuidExcludingCurrent(ped: Ped, filterKey: Hash, ignoreEmptyAmmo: boolean): bytes[16]
```

## Parameters

- `ped` (Ped): Handle of an existing ped.
- `filterKey` (Hash): Zero for no filter, otherwise a selection key on the item record. Its exact meaning is not confirmed yet.
- `ignoreEmptyAmmo` (boolean): True to allow selection even when the ammo reserve is empty.

## Returns

Finds another weapon for the ped and writes its inventory ID if it passes the filters.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetPedWeaponGuidExcludingCurrent(ped, filterKey, ignoreEmptyAmmo)
```
