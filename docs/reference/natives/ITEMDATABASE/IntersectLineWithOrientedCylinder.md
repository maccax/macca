---
name: IntersectLineWithOrientedCylinder
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# IntersectLineWithOrientedCylinder

Tests a line or segment against an oriented flat-ended cylinder and returns the point, normal and signed distance.

```lua
IntersectLineWithOrientedCylinder(shapeCenter: vector3, rotation: vector3, halfHeight: number, cylinderRadius: number, segmentStart: vector3, segmentEnd: vector3, segmentOnly: boolean, rotationOrder: integer): (boolean, vector3, vector3, number)
```

## Parameters

- `shapeCenter` (vector3): Shape center in world coordinates.
- `rotation` (vector3): Three rotation angles in degrees.
- `halfHeight` (number): Strictly positive half-height along the cylinder's local vertical axis.
- `cylinderRadius` (number): Strictly positive radius of the circular cross section.
- `segmentStart` (vector3): Starting point of the line or segment.
- `segmentEnd` (vector3): Second point, distinct from the first, defining the direction.
- `segmentOnly` (boolean): True to require a hit between the two points, including either endpoint.
- `rotationOrder` (integer): Rotation order from 0 through 5.

## Returns

- `result` (boolean): Tests a line or segment against an oriented flat-ended cylinder and returns the point, normal and signed distance.
- `hitOut` (vector3): Intersection point on success.
- `normalOut` (vector3): Surface normal.
- `distanceOut` (number): Signed distance from the start. Ignore this output on failure.

## Notes

Client only. Checked in game on 22/12/2026: the exact entry point and distance on a cylinder of 3 m radius. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- does the player look at an upright cylinder, one metre wide, five metres ahead?
local me = PlayerPedId()
local eyes = GetEntityCoords(me)
local center = GetOffsetFromEntityInWorldCoords(me, vector3(0.0, 5.0, 0.0))
local hit, at = IntersectLineWithOrientedCylinder(center, vector3(0.0, 0.0, 0.0), 1.0, 0.5, eyes, eyes + GetEntityForwardVector(me) * 10.0, true, 2)
print(hit, at)
```

See also: IntersectLineWithOrientedBox, IntersectLineWithRectangle
