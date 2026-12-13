---
name: IsWeaponAGun
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# IsWeaponAGun

Checks the firearm classification of a weapon definition.

```lua
IsWeaponAGun(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true if the definition is flagged as a firearm.

## Notes

Client only.

See also: IsWeaponValid, GetWeapontypeGroup, IsWeaponMeleeWeapon
