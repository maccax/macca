---
name: IsWeaponThrowable
kind: native
category: WEAPON
status: stable
confidence: verified
---

# IsWeaponThrowable

Checks whether a weapon belongs to the throwable group.

```lua
IsWeaponThrowable(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true for the throwable group.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponThrowable('weaponspec_pistol_service_default'))
```

See also: IsWeaponValid, GetWeapontypeGroup, IsWeaponAGun
