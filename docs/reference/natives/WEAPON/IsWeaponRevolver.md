---
name: IsWeaponRevolver
kind: native
category: WEAPON
status: stable
confidence: strong
---

# IsWeaponRevolver

Checks whether a weapon belongs to the revolver group.

```lua
IsWeaponRevolver(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true for the revolver group.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponRevolver('weaponspec_pistol_service_default'))
```

See also: IsWeaponValid, GetWeapontypeGroup, IsWeaponAGun
