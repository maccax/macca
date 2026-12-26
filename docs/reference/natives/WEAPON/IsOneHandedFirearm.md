---
name: IsOneHandedFirearm
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# IsOneHandedFirearm

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the definition describes a one-handed gun.

```lua
IsOneHandedFirearm(weaponHash: Hash): boolean
```

## Parameters

- `weaponHash` (Hash): Weapon definition hash.

## Returns

Checks whether the definition describes a one-handed gun.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- weaponHash: weapon definition hash
print(IsOneHandedFirearm(weaponHash))
```
