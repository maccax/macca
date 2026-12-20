---
name: IsWeaponAGun
kind: native
category: WEAPON
status: stable
confidence: verified
---

# IsWeaponAGun

Checks the firearm classification of a weapon definition.

```lua
IsWeaponAGun(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true if the definition is flagged as a firearm.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponAGun('weaponspec_pistol_service_default'))
```

See also: IsWeaponValid, GetWeapontypeGroup, IsWeaponMeleeWeapon
