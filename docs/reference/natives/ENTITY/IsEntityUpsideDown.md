---
name: IsEntityUpsideDown
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityUpsideDown

Tests whether the entity’s orientation meets the upside-down threshold.

```lua
IsEntityUpsideDown(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity’s orientation meets the upside-down threshold.

## Notes

Client only. The upright component threshold is 0.3 inclusive.
