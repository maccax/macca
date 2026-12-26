---
name: SetAmmoTypeForPedWeaponObject
kind: native
category: VEHICLE
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local me = PlayerPedId()
SetAmmoTypeForPedWeaponObject(me, GetCurrentPedWeaponEntityIndex(me, 0), ammoType)
```
