---
name: AddNavmeshBlockingObject
kind: native
category: PATH
status: stable
confidence: strong
---

# AddNavmeshBlockingObject

Registers an oriented obstruction in the navigation mesh and returns its handle.

```lua
AddNavmeshBlockingObject(center: vector3, dimensions: vector3, heading: number, nodeFlags: integer): integer
```

## Parameters

- `center` (vector3): World-space location as x, y and z in metres.
- `dimensions` (vector3): Size on the three local axes of the navigation obstruction.
- `heading` (number): Orientation angle. The angular unit and positive direction are not confirmed yet.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are not confirmed yet.

## Returns

A navigation obstacle handle to use for later updates or removal.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. Macca releases what you got from it when your resource stops.

## Example

```lua
-- an obstacle of two metres by two, for those who look for their way
local me = PlayerPedId()
local at = GetOffsetFromEntityInWorldCoords(me, vector3(0.0, 3.0, 0.0))
local obstacle = AddNavmeshBlockingObject(at, vector3(2.0, 2.0, 2.0), GetEntityHeading(me), 0)
print(obstacle)
```

See also: DoesNavmeshBlockingObjectExist, RemoveNavmeshBlockingObject, UpdateNavmeshBlockingObject
