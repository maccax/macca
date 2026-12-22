---
name: HasWeaponObjectComponent
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# HasWeaponObjectComponent

Checks whether the weapon object has the specified component.

```lua
HasWeaponObjectComponent(weaponObject: Entity, component: Hash): boolean
```

## Parameters

- `weaponObject` (Entity): Existing weapon object.
- `component` (Hash): Hash of the component to look for.

## Returns

Checks whether the weapon object has the specified component.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
HasWeaponObjectComponent(weaponObject, component)
```
