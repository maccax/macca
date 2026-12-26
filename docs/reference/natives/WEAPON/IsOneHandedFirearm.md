---
name: IsOneHandedFirearm
kind: native
category: WEAPON
status: stable
confidence: strong
---

# IsOneHandedFirearm

Checks whether the definition describes a one-handed gun.

```lua
IsOneHandedFirearm(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition hash.

## Returns

True if the definition describes a one-handed firearm.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsOneHandedFirearm('weaponspec_pistol_default'))
```
