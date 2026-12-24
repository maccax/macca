---
name: UpdateNavmeshBlockingObject
kind: native
category: PATH
status: stable
confidence: strong
---

# UpdateNavmeshBlockingObject

Updates the position, dimensions and orientation of a navigation obstruction.

```lua
UpdateNavmeshBlockingObject(obstacle: integer, position: vector3, dimensions: vector3, heading: number, nodeFlags: integer): void
```

## Parameters

- `obstacle` (integer): Handle returned for a navigation blocking object.
- `position` (vector3): World-space location as x, y and z in world distance units.
- `dimensions` (vector3): Size on the three local axes of the navigation obstruction.
- `heading` (number): Orientation angle. The angular unit and positive direction are unconfirmed.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are unconfirmed.

## Returns

No direct return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- the obstacle follows the stand it stands for
local function moveObstacle(obstacle, stand)
    UpdateNavmeshBlockingObject(obstacle, GetEntityCoords(stand), vector3(2.0, 2.0, 2.0), GetEntityHeading(stand), 0)
end
```

See also: AddNavmeshBlockingObject, DoesNavmeshBlockingObjectExist, RemoveNavmeshBlockingObject
