---
name: IsWeaponValid
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# IsWeaponValid

Looks up a weapon definition by its name or hash.

```lua
IsWeaponValid(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true if the definition exists.

## Notes

Client only.

See also: GetWeapontypeGroup, IsWeaponAGun, IsWeaponMeleeWeapon
