---
name: IsWeaponMeleeWeapon
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# IsWeaponMeleeWeapon

Checks whether a weapon belongs to the melee group.

```lua
IsWeaponMeleeWeapon(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true for the melee group.

## Notes

Client only.

See also: IsWeaponValid, GetWeapontypeGroup, IsWeaponAGun
