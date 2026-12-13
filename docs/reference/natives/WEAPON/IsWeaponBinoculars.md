---
name: IsWeaponBinoculars
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# IsWeaponBinoculars

Checks the binoculars classification of a weapon definition.

```lua
IsWeaponBinoculars(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true when the binoculars property is present.

## Notes

Client only.

See also: IsWeaponKit, IsWeaponKit2, IsWeaponKnife
