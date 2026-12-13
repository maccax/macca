---
name: GetClosestPointOnLine
kind: native
category: MISC
status: experimental
confidence: verified
---

# GetClosestPointOnLine

Projects a point onto a line. The switch limits the projection to the segment between the two endpoints.

```lua
GetClosestPointOnLine(point: vector3, lineStart: vector3, lineEnd: vector3, clampToSegment: boolean): vector3
```

## Parameters

- `point` (vector3): World-space location as x, y and z in world distance units.
- `lineStart` (vector3): Starting point in world coordinates.
- `lineEnd` (vector3): Endpoint in world coordinates.
- `clampToSegment` (boolean): True clamps to either endpoint outside the segment. False permits projection beyond the endpoints. Observed examples include true.

## Returns

A three-component position in world coordinates.

## Notes

Client only.
