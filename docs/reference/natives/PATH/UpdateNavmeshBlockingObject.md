---
name: UpdateNavmeshBlockingObject
kind: native
category: PATH
status: experimental
confidence: probable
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

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: AddNavmeshBlockingObject, DoesNavmeshBlockingObjectExist, RemoveNavmeshBlockingObject
