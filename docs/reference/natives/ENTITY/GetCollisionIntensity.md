---
name: GetCollisionIntensity
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetCollisionIntensity

Returns the collision intensity reported for this entity, or zero if unavailable.

```lua
GetCollisionIntensity(entity: Entity): number
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The collision intensity reported for this entity, or zero if unavailable.

## Notes

Client only.
