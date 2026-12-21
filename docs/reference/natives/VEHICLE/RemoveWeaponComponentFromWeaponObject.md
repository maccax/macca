---
name: RemoveWeaponComponentFromWeaponObject
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# RemoveWeaponComponentFromWeaponObject

Requests removal of one weapon component. True means the request was submitted. Check the resulting component list separately.

```lua
RemoveWeaponComponentFromWeaponObject(weaponObject: Entity, componentHash: Hash): boolean
```

## Parameters

- `weaponObject` (Entity): Existing weapon object.
- `componentHash` (Hash): Weapon component hash.

## Returns

Requests removal of one weapon component. True means the request was submitted. Check the resulting component list separately.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RemoveWeaponComponentFromWeaponObject(weaponObject, componentHash)
```
