---
name: IsWeaponSilent
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# IsWeaponSilent

Checks whether a weapon definition has the silent property.

```lua
IsWeaponSilent(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true when the definition is flagged as silent.

## Notes

Client only.

See also: IsWeaponBinoculars, IsWeaponKit, IsWeaponKit2
