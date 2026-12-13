---
name: IsEntityTouchingEntity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityTouchingEntity

Tests whether the entities are touching.

```lua
IsEntityTouchingEntity(entity: Entity, otherEntity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `otherEntity` (Entity): Handle of the second entity in the pair.

## Returns

True if the entities are touching.

## Notes

Client only.

See also: GetEntityForwardVector
