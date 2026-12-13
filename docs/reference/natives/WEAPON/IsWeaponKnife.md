---
name: IsWeaponKnife
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# IsWeaponKnife

Checks the knife classification on a weapon definition.

```lua
IsWeaponKnife(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true when the knife property is present.

## Notes

Client only.

See also: IsWeaponBinoculars, IsWeaponKit, IsWeaponKit2
