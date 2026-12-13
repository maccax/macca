---
name: HasCollisionLoadedAroundEntity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# HasCollisionLoadedAroundEntity

Tests whether collision data has loaded around the entity.

```lua
HasCollisionLoadedAroundEntity(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if collision data has loaded around the entity.

## Notes

Client only.

See also: SetEntityShouldFreezeWaitingOnCollision, FreezeEntityPosition
