---
name: IsEntityAnObject
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityAnObject

Tests whether the entity belongs to the object class.

```lua
IsEntityAnObject(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity belongs to the object class.

## Notes

Client only.

See also: DoesEntityHavePhysics, DeleteCarriable
