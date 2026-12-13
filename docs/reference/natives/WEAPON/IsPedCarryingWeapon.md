---
name: IsPedCarryingWeapon
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# IsPedCarryingWeapon

Checks for a matching weapon instance in the character’s inventory.

```lua
IsPedCarryingWeapon(ped: Ped, weaponHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true if the inventory lookup finds a matching weapon.

## Notes

Client only.

See also: GiveWeaponCollectionToPed, HasPedGotWeapon
