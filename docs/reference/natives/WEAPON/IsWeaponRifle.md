---
name: IsWeaponRifle
kind: native
category: WEAPON
status: stable
confidence: strong
---

# IsWeaponRifle

Checks whether a weapon belongs to the rifle group.

```lua
IsWeaponRifle(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true for the rifle group.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponRifle('weaponspec_pistol_service_default'))
```

See also: IsWeaponValid, GetWeapontypeGroup, IsWeaponAGun
