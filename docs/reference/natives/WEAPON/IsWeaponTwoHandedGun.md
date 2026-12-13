---
name: IsWeaponTwoHandedGun
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# IsWeaponTwoHandedGun

Tests the gun classification and requires the two-handed flag to be set.

```lua
IsWeaponTwoHandedGun(weaponCode: uint32): boolean
```

## Parameters

- `weaponCode` (uint32): 32-bit weapon definition code.

## Returns

Boolean result of the operation.

## Notes

Experimental client call.

See also: Unnamed_14833, IsWeaponOneHandedGun
