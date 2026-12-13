---
name: IsEntityOccluded
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityOccluded

Tests whether the visibility system considers the entity occluded.

```lua
IsEntityOccluded(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the visibility system considers the entity occluded.

## Notes

Client only.

See also: IsEntityOnScreen, IsTrackedEntityVisible, SetEntityAsMissionEntity
