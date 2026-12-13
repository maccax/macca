---
name: IsWeaponShotgun
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# IsWeaponShotgun

Checks whether a weapon belongs to the shotgun group.

```lua
IsWeaponShotgun(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true for the shotgun group.

## Notes

Client only.

See also: IsWeaponValid, GetWeapontypeGroup, IsWeaponAGun
