---
name: IsWeaponRifle
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# IsWeaponRifle

Checks whether a weapon belongs to the rifle group.

```lua
IsWeaponRifle(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true for the rifle group.

## Notes

Client only.

See also: IsWeaponValid, GetWeapontypeGroup, IsWeaponAGun
