---
name: IsWeaponThrowable
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# IsWeaponThrowable

Checks whether a weapon belongs to the throwable group.

```lua
IsWeaponThrowable(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true for the throwable group.

## Notes

Client only.

See also: IsWeaponValid, GetWeapontypeGroup, IsWeaponAGun
