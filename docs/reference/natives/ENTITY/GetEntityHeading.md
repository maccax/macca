---
name: GetEntityHeading
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityHeading

Returns the entity's heading in degrees, normalized to one turn.

```lua
GetEntityHeading(entity: Entity): number
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

The entity's heading in degrees, normalized to one turn.

## Notes

Client only. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. A heading goes from 0 to 360: 0 is north, 90 west.

## Example

```lua
print(GetEntityHeading(PlayerPedId())) -- 0 to 360, 0 is north, 90 west
```

See also: SetEntityHeading, SetEntityCoordsNoOffset, GetAngleBetween2dVectors, GetHeadingFromVector2d
