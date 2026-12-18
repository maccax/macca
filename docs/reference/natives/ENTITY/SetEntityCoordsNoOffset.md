---
name: SetEntityCoordsNoOffset
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityCoordsNoOffset

Moves an entity to the supplied world position.

```lua
SetEntityCoordsNoOffset(entity: Entity, position: vector3, optionA: boolean, optionB: boolean, optionC: boolean, optionD: number): void
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `position` (vector3): World position in x, y and z, in world distance units.
- `optionA` (boolean): Additional option. Its gameplay effect remains unknown.
- `optionB` (boolean): Additional option. Its gameplay effect remains unknown.
- `optionC` (boolean): Additional option. Its gameplay effect remains unknown.
- `optionD` (number): Additional option. Its gameplay effect remains unknown.

## Returns

No return value.

## Notes

Client only. A direct placement uses false, false, false, 0.0 after the position. The individual options are unconfirmed.

## Example

```lua
local function movePed(ped, position)
    SetEntityCoordsNoOffset(ped, position, false, false, false, 0.0)
end
```

See also: GetEntityHeading, GetEntityCoords, IsPlayerTeleportActive
