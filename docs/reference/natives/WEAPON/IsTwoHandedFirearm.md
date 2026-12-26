---
name: IsTwoHandedFirearm
kind: native
category: WEAPON
status: stable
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

True if the definition describes a two-handed firearm.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsTwoHandedFirearm('weaponspec_pistol_default'))
```
