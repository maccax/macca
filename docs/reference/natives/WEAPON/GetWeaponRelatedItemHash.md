---
name: GetWeaponRelatedItemHash
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetWeaponRelatedItemHash

Returns an item key associated with the weapon, or zero if its definition is missing. The exact relationship is not confirmed yet.

```lua
GetWeaponRelatedItemHash(weaponHash: Hash): Hash
```

## Parameters

- `weaponHash` (Hash): Weapon definition hash.

## Returns

An item key associated with the weapon, or 0 if the weapon definition is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetWeaponRelatedItemHash('weaponspec_pistol_default'))
```
