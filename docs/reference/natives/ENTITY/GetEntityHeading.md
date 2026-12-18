---
name: GetEntityHeading
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityHeading

Returns the entity's heading in radians, normalized to one turn.

```lua
GetEntityHeading(entity: Entity): number
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

The entity's heading in radians, normalized to one turn.

## Notes

Client only.

## Example

```lua
local radians = GetEntityHeading(PlayerPedId())
print(math.deg(radians))
```

See also: SetEntityHeading, SetEntityCoordsNoOffset, GetAngleBetween2dVectors, GetHeadingFromVector2d
