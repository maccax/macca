---
name: RequestEntityVisibilityTracking
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# RequestEntityVisibilityTracking

Requests visibility tracking for subsequent queries on the same entity.

```lua
RequestEntityVisibilityTracking(entity: Entity): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

No return value.

## Notes

Client only.

See also: FreezeEntityPosition, SetEntityCollision
