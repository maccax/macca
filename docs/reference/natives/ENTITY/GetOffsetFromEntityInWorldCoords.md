---
name: GetOffsetFromEntityInWorldCoords
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# GetOffsetFromEntityInWorldCoords

Returns the world position of a point specified in the entity’s local axes.

```lua
GetOffsetFromEntityInWorldCoords(entity: Entity, offset: vector3): vector3
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `offset` (vector3): Displacement from the reference origin along its axes, in metres.

## Returns

The world position of a point specified in the entity’s local axes.

## Notes

Client only.

See also: GetOffsetFromCoordAndHeadingInWorldCoords, GetOffsetFromEntityGivenWorldCoords, ApplyForceToEntity
