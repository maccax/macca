---
name: HasEntityBeenDamagedByAnyObject
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# HasEntityBeenDamagedByAnyObject

Tests whether the entity's damage history includes an object.

```lua
HasEntityBeenDamagedByAnyObject(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity's damage history includes an object.

## Notes

Client only.
