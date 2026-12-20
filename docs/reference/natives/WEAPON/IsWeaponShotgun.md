---
name: IsWeaponShotgun
kind: native
category: WEAPON
status: stable
confidence: verified
---

# IsWeaponShotgun

Checks whether a weapon belongs to the shotgun group.

```lua
IsWeaponShotgun(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true for the shotgun group.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponShotgun('weaponspec_pistol_service_default'))
```

See also: IsWeaponValid, GetWeapontypeGroup, IsWeaponAGun
