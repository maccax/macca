---
name: GetAmmoRecommendedTypeForWeapon
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# GetAmmoRecommendedTypeForWeapon

Looks up the ammunition type recommended by a weapon definition.

```lua
GetAmmoRecommendedTypeForWeapon(weaponHash: Hash): Hash
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

Ammunition type hash, or 0 if none can be resolved.

## Notes

Client only.

See also: GetCurrentAmmoTypeFromGuid, GetPedAmmoTypeFromWeapon, SetAmmoTypeForPedWeapon
