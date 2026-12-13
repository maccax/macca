---
name: SetEntityNoWeaponDecals
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SetEntityNoWeaponDecals

Changes whether weapon impact decals are suppressed on the entity.

```lua
SetEntityNoWeaponDecals(entity: Entity, disabled: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `disabled` (boolean): True suppresses the behaviour. False lifts the restriction.

## Returns

No return value.

## Notes

Experimental client call.
