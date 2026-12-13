---
name: AddNavmeshBlockingObject
kind: native
category: PATH
status: experimental
confidence: probable
---

# AddNavmeshBlockingObject

Registers an oriented obstruction in the navigation mesh and returns its handle.

```lua
AddNavmeshBlockingObject(center: vector3, dimensions: vector3, heading: number, nodeFlags: integer): integer
```

## Parameters

- `center` (vector3): World-space location as x, y and z in world distance units.
- `dimensions` (vector3): Size on the three local axes of the navigation obstruction.
- `heading` (number): Orientation angle. The angular unit and positive direction are unconfirmed.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are unconfirmed.

## Returns

A navigation obstacle handle to use for later updates or removal.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: DoesNavmeshBlockingObjectExist, RemoveNavmeshBlockingObject, UpdateNavmeshBlockingObject
