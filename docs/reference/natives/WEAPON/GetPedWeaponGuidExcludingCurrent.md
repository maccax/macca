---
name: GetPedWeaponGuidExcludingCurrent
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetPedWeaponGuidExcludingCurrent

Finds another weapon for the ped and writes its inventory ID if it passes the filters.

```lua
GetPedWeaponGuidExcludingCurrent(ped: Ped, filterKey: Hash, ignoreEmptyAmmo: boolean): bytes[16]
```

## Parameters

- `ped` (Ped): Handle of an existing ped.
- `filterKey` (Hash): Zero for no filter, otherwise a selection key on the item record. Its exact meaning is not confirmed yet.
- `ignoreEmptyAmmo` (boolean): True to allow selection even when the ammo reserve is empty.

## Returns

The inventory ID of another weapon matching the ped's filters, excluding the current weapon.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedWeaponGuidExcludingCurrent(PlayerPedId(), filterKey, true))
```
