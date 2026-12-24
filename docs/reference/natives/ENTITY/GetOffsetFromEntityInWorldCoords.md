---
name: GetOffsetFromEntityInWorldCoords
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetOffsetFromEntityInWorldCoords

Returns the world position of a point specified in the entity's local axes.

```lua
GetOffsetFromEntityInWorldCoords(entity: Entity, offset: vector3): vector3
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `offset` (vector3): Displacement from the reference origin along its axes, in metres.

## Returns

The world position of a point specified in the entity's local axes.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the place two metres in front of the player
print(GetOffsetFromEntityInWorldCoords(PlayerPedId(), vector3(0.0, 2.0, 0.0)))
```

See also: GetOffsetFromCoordAndHeadingInWorldCoords, GetOffsetFromEntityGivenWorldCoords, ApplyForceToEntity
