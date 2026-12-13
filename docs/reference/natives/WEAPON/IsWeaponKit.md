---
name: IsWeaponKit
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# IsWeaponKit

Checks the first kit classification on a weapon definition.

```lua
IsWeaponKit(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true if the first kit property is present. A definition may be checked with IsWeaponKit2 separately.

## Notes

Client only.

See also: IsWeaponBinoculars, IsWeaponKit2, IsWeaponKnife
