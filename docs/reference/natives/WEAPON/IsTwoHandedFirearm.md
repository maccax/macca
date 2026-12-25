---
name: IsTwoHandedFirearm
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# IsTwoHandedFirearm

Checks whether the definition describes a two-handed gun.

```lua
IsTwoHandedFirearm(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition hash.

## Returns

Checks whether the definition describes a two-handed gun.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- weaponHash: weapon definition hash
print(IsTwoHandedFirearm(weaponHash))
```
