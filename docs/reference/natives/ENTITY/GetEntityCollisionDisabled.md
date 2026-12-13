---
name: GetEntityCollisionDisabled
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetEntityCollisionDisabled

Tests whether collision is disabled for the entity.

```lua
GetEntityCollisionDisabled(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if collision is disabled for the entity.

## Notes

Client only.

See also: SetEntityCollision, SetEntityCompletelyDisableCollision
