---
name: GetWeaponRelatedItemHash
kind: native
category: WEAPON
status: experimental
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

Returns an item key associated with the weapon, or zero if its definition is missing. The exact relationship is not confirmed yet.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- weaponHash: weapon definition hash
print(GetWeaponRelatedItemHash(weaponHash))
```
