---
name: IsWeaponRevolver
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# IsWeaponRevolver

Checks whether a weapon belongs to the revolver group.

```lua
IsWeaponRevolver(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true for the revolver group.

## Notes

Client only.

See also: IsWeaponValid, GetWeapontypeGroup, IsWeaponAGun
