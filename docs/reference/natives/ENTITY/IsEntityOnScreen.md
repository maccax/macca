---
name: IsEntityOnScreen
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityOnScreen

Tests whether the entity is reported on screen.

```lua
IsEntityOnScreen(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity is reported on screen.

## Notes

Client only.

See also: IsEntityOccluded
