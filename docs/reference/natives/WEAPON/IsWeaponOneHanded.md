---
name: IsWeaponOneHanded
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# IsWeaponOneHanded

Checks whether a weapon is classified for one-handed use.

```lua
IsWeaponOneHanded(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true when the one-handed classification matches.

## Notes

Client only.

See also: IsWeaponTwoHanded
