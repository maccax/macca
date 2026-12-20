---
name: IsWeaponKit2
kind: native
category: WEAPON
status: stable
confidence: strong
---

# IsWeaponKit2

Checks the second kit classification on a weapon definition.

```lua
IsWeaponKit2(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true if the second kit property is present.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponKit2('weaponspec_pistol_service_default'))
```

See also: IsWeaponBinoculars, IsWeaponKit, IsWeaponKnife
