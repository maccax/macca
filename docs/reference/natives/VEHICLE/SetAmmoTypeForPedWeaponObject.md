---
name: SetAmmoTypeForPedWeaponObject
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# SetAmmoTypeForPedWeaponObject

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Changes the ammo type for the ped's weapon identified by its object.

```lua
SetAmmoTypeForPedWeaponObject(ped: Ped, weaponObject: Entity, ammoType: Hash): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `weaponObject` (Entity): Existing weapon object.
- `ammoType` (Hash): Ammo type hash.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetAmmoTypeForPedWeaponObject(ped, weaponObject, ammoType)
```
