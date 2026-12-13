---
name: SetAmmoTypeForPedWeapon
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# SetAmmoTypeForPedWeapon

Selects a compatible ammunition type for a weapon in the character's inventory.

```lua
SetAmmoTypeForPedWeapon(ped: Ped, weaponHash: Hash, ammoType: Hash): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.
- `ammoType` (Hash): Ammunition definition supported by this weapon. An incompatible type leaves the configuration unchanged.

## Returns

No return value.

## Notes

Client only.

See also: GetAmmoRecommendedTypeForWeapon, GetCurrentAmmoTypeFromGuid, GetPedAmmoTypeFromWeapon
