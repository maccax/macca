---
name: DoesEntityHavePhysics
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# DoesEntityHavePhysics

Tests whether the entity has a physics representation.

```lua
DoesEntityHavePhysics(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity has a physics representation.

## Notes

Client only.

See also: IsEntityAnObject
