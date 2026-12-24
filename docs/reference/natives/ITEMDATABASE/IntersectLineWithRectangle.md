---
name: IntersectLineWithRectangle
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# IntersectLineWithRectangle

Tests a line or segment against a rectangle defined by its center and two adjacent side midpoints. Writes the hit point and signed distance.

```lua
IntersectLineWithRectangle(shapeCenter: vector3, axisPointA: vector3, axisPointB: vector3, segmentStart: vector3, segmentEnd: vector3, bothSides: boolean, segmentOnly: boolean): (boolean, vector3, number)
```

## Parameters

- `shapeCenter` (vector3): Shape center in world coordinates.
- `axisPointA` (vector3): Midpoint of one side, half a width from the center.
- `axisPointB` (vector3): Midpoint of the adjacent side along the second axis perpendicular to the first.
- `segmentStart` (vector3): Starting point of the line or segment.
- `segmentEnd` (vector3): Second point, distinct from the first, defining the direction.
- `bothSides` (boolean): True to accept either side of the plane. Otherwise the axis order determines the accepted side.
- `segmentOnly` (boolean): True to require a hit between the two points, including either endpoint.

## Returns

- `result` (boolean): Tests a line or segment against a rectangle defined by its center and two adjacent side midpoints. Writes the hit point and signed distance.
- `hitOut` (vector3): Intersection point on success.
- `distanceOut` (number): Signed distance from the start. Ignore this output on failure.

## Notes

Client only. Checked in game on 22/12/2026: the exact point and distance on a rectangle.

## Example

```lua
-- does the player look at a door of one metre by two, five metres ahead?
local me = PlayerPedId()
local eyes = GetEntityCoords(me)
local center = GetOffsetFromEntityInWorldCoords(me, vector3(0.0, 5.0, 0.0))
local side = GetOffsetFromEntityInWorldCoords(me, vector3(0.5, 5.0, 0.0))
local hit, at, distance = IntersectLineWithRectangle(center, side, center + vector3(0.0, 0.0, 1.0), eyes, eyes + GetEntityForwardVector(me) * 10.0, true, true)
print(hit, at, distance)
```

See also: IntersectLineWithOrientedBox, IntersectLineWithOrientedCylinder
