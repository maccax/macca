---
name: SetAmmoTypeForPedWeaponObject
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# SetAmmoTypeForPedWeaponObject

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
