---
name: IsWeaponSmg
kind: native
category: WEAPON
status: stable
confidence: verified
---

# IsWeaponSmg

Checks whether the weapon belongs to the submachine gun group.

```lua
IsWeaponSmg(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Hash of the weapon to check.

## Returns

Checks whether the weapon belongs to the submachine gun group.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponSmg('weaponspec_pistol_service_default'))
```
