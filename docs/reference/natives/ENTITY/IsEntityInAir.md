---
name: IsEntityInAir
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityInAir

Tests whether the entity is airborne.

```lua
IsEntityInAir(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity is airborne.

## Notes

Client only.

See also: SetEntityShouldFreezeWaitingOnCollision, IsEntityInWater
