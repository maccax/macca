---
name: IsWeaponSportsEquipment
kind: native
category: WEAPON
status: stable
confidence: strong
---

# IsWeaponSportsEquipment

Tests whether the weapon definition has the sports-equipment classification.

```lua
IsWeaponSportsEquipment(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Hash of the weapon definition.

## Returns

Boolean. Tests whether the weapon definition has the sports-equipment classification.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponSportsEquipment('weaponspec_pistol_service_default'))
```

See also: IsWeaponSelectionDisabled
