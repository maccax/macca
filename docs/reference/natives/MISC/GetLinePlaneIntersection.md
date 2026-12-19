---
name: GetLinePlaneIntersection
kind: native
category: MISC
status: stable
confidence: verified
---

# GetLinePlaneIntersection

Tests for a line-plane intersection and provides the intersection parameter.

```lua
GetLinePlaneIntersection(lineStart: vector3, lineEnd: vector3, planePoint: vector3, planeNormal: vector3): (boolean, number)
```

## Parameters

- `lineStart` (vector3): Starting point in world coordinates.
- `lineEnd` (vector3): Endpoint in world coordinates.
- `planePoint` (vector3): A point on the plane, in the same coordinate system as the line.
- `planeNormal` (vector3): Direction perpendicular to the plane. Supply a nonzero vector.

## Returns

- `intersects` (boolean): True for a successful query. Consume the output fields only on success.
- `fractionOut` (number): Line parameter, between 0 and 1 on the segment.

## Notes

Client only. Checked in game on 19/12/2026: a plane halfway along the segment gives 0.5.

## Example

```lua
local intersects, fractionOut = GetLinePlaneIntersection(GetEntityCoords(PlayerPedId()), GetEntityCoords(PlayerPedId()), GetEntityCoords(PlayerPedId()), GetEntityCoords(PlayerPedId()))
print(intersects, fractionOut)
```
