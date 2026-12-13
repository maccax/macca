---
name: IsWeaponKit2
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# IsWeaponKit2

Checks the second kit classification on a weapon definition.

```lua
IsWeaponKit2(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true if the second kit property is present.

## Notes

Client only.

See also: IsWeaponBinoculars, IsWeaponKit, IsWeaponKnife
