---
name: IsEntityWaitingForWorldCollision
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityWaitingForWorldCollision

Tests whether the entity is waiting for world collision data.

```lua
IsEntityWaitingForWorldCollision(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity is waiting for world collision data.

## Notes

Client only.
