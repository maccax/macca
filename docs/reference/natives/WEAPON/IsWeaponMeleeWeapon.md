---
name: IsWeaponMeleeWeapon
kind: native
category: WEAPON
status: stable
confidence: verified
---

# IsWeaponMeleeWeapon

Checks whether a weapon belongs to the melee group.

```lua
IsWeaponMeleeWeapon(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true for the melee group.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponMeleeWeapon('weaponspec_pistol_service_default'))
```

See also: IsWeaponValid, GetWeapontypeGroup, IsWeaponAGun
