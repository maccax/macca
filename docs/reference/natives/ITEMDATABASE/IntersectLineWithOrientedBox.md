---
name: IntersectLineWithOrientedBox
kind: native
category: ITEMDATABASE
status: stable
confidence: strong
---

# IntersectLineWithOrientedBox

Tests a line or segment against an oriented box. On success, writes the hit point, the scaled face vector and the signed distance.

```lua
IntersectLineWithOrientedBox(shapeCenter: vector3, rotation: vector3, boxSize: vector3, segmentStart: vector3, segmentEnd: vector3, segmentOnly: boolean, rotationOrder: integer): (boolean, vector3, vector3, number)
```

## Parameters

- `shapeCenter` (vector3): Shape center in world coordinates.
- `rotation` (vector3): Three rotation angles in degrees.
- `boxSize` (vector3): Positive full box dimensions along its three local axes.
- `segmentStart` (vector3): Starting point of the line or segment.
- `segmentEnd` (vector3): Second point, distinct from the first, defining the direction.
- `segmentOnly` (boolean): True to require a hit between the two points, including either endpoint.
- `rotationOrder` (integer): Rotation order from 0 through 5.

## Returns

- `result` (boolean): Tests a line or segment against an oriented box. On success, writes the hit point, the scaled face vector and the signed distance.
- `hitOut` (vector3): Intersection point on success.
- `faceOut` (vector3): Axis pointing to the hit face, scaled by the corresponding half-size.
- `distanceOut` (number): Signed distance from the start. Ignore this output on failure.

## Notes

Client only. Checked in game on 22/12/2026: the exact entry point and distance on a 4 m box, and nothing when the line passes beside it. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- Does the line of sight go through a 4 m box?
local eye = GetGameplayCamCoord()
local hit, point, face, distance = IntersectLineWithOrientedBox(vector3(-2036.0, -5684.0, 3.0), vector3(0.0, 0.0, 0.0), vector3(4.0, 4.0, 4.0), eye, eye + vector3(0.0, 50.0, 0.0), true, 2)
if hit then print('entered after', distance, 'm') end
```

See also: IntersectLineWithOrientedCylinder, IntersectLineWithRectangle
