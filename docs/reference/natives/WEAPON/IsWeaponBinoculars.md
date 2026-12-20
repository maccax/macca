---
name: IsWeaponBinoculars
kind: native
category: WEAPON
status: stable
confidence: strong
---

# IsWeaponBinoculars

Checks the binoculars classification of a weapon definition.

```lua
IsWeaponBinoculars(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true when the binoculars property is present.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponBinoculars('weaponspec_pistol_service_default'))
```

See also: IsWeaponKit, IsWeaponKit2, IsWeaponKnife
