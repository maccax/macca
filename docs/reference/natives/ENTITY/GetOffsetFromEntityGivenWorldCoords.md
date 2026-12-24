---
name: GetOffsetFromEntityGivenWorldCoords
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetOffsetFromEntityGivenWorldCoords

Returns the local offset of a world point from the entity's origin, in metres.

```lua
GetOffsetFromEntityGivenWorldCoords(entity: Entity, position: vector3): vector3
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `position` (vector3): World position in metres, ordered x, y, z.

## Returns

The local offset of a world point from the entity's origin, in metres.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- is this place in front of the player (y above 0) or behind?
local offset = GetOffsetFromEntityGivenWorldCoords(PlayerPedId(), vector3(-2031.6, -5680.0, 3.0))
print(offset.y > 0.0 and 'in front' or 'behind')
```

See also: GetOffsetFromCoordAndHeadingInWorldCoords, GetOffsetFromEntityInWorldCoords, GetWorldPositionOfEntityBone
