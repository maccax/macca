---
name: IsWeaponSilent
kind: native
category: WEAPON
status: stable
confidence: strong
---

# IsWeaponSilent

Checks whether a weapon definition has the silent property.

```lua
IsWeaponSilent(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true when the definition is flagged as silent.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponSilent('weaponspec_pistol_service_default'))
```

See also: IsWeaponBinoculars, IsWeaponKit, IsWeaponKit2
