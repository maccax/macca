---
name: IsTrackedEntityVisible
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsTrackedEntityVisible

Tests whether the tracked entity is currently reported visible.

```lua
IsTrackedEntityVisible(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the tracked entity is currently reported visible.

## Notes

Client only. Request visibility tracking before interpreting the result.

See also: WouldEntityBeOccluded, IsEntityOccluded, GetIsAnimal
