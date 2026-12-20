---
name: GetWeapontypeGroup
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetWeapontypeGroup

Looks up the group assigned to a weapon definition.

```lua
GetWeapontypeGroup(weaponHash: Hash): Hash
```

## Parameters

- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

Group hash, or 0 for an unknown definition. Examples include rifle 0x39D5C192 and shotgun 0x33431399.

## Notes

Client only. Other group values include 0xC715F939, 0xDCE4BB7D and 0x992827F7. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetWeapontypeGroup('weaponspec_pistol_service_default'))
```

See also: IsWeaponValid, IsWeaponAGun, IsWeaponMeleeWeapon
