---
name: IsWeaponPistol
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# IsWeaponPistol

Checks whether a weapon belongs to the pistol group.

```lua
IsWeaponPistol(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true for the pistol group.

## Notes

Client only.

See also: IsWeaponValid, GetWeapontypeGroup, IsWeaponAGun
