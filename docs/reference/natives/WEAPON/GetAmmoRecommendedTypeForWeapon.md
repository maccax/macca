---
name: GetAmmoRecommendedTypeForWeapon
kind: native
category: WEAPON
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetAmmoRecommendedTypeForWeapon('weaponspec_pistol_service_default'))
```

See also: GetCurrentAmmoTypeFromGuid, GetPedAmmoTypeFromWeapon, SetAmmoTypeForPedWeapon
