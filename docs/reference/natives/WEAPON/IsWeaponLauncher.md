---
name: IsWeaponLauncher
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# IsWeaponLauncher

Tests membership in the launcher weapon group. An unknown weapon gives false.

```lua
IsWeaponLauncher(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Hash of the weapon definition.

## Returns

Boolean. Tests membership in the launcher weapon group.

## Notes

Experimental client call.
