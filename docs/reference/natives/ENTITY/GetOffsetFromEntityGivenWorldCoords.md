---
name: GetOffsetFromEntityGivenWorldCoords
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# GetOffsetFromEntityGivenWorldCoords

Returns the local offset of a world point from the entity’s origin, in metres.

```lua
GetOffsetFromEntityGivenWorldCoords(entity: Entity, position: vector3): vector3
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `position` (vector3): World position in metres, ordered x, y, z.

## Returns

The local offset of a world point from the entity’s origin, in metres.

## Notes

Client only.

See also: GetOffsetFromCoordAndHeadingInWorldCoords, GetOffsetFromEntityInWorldCoords, GetWorldPositionOfEntityBone
