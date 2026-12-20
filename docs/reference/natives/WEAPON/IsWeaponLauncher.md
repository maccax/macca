---
name: IsWeaponLauncher
kind: native
category: WEAPON
status: stable
confidence: verified
---

# IsWeaponLauncher

Tests membership in the launcher weapon group. An unknown weapon gives false.

```lua
IsWeaponLauncher(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Hash of the weapon definition.

## Returns

Boolean. Tests membership in the launcher weapon group.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponLauncher('weaponspec_pistol_service_default'))
```
