---
name: GetLinePlaneIntersection
kind: native
category: MISC
status: experimental
confidence: guess
---

# GetLinePlaneIntersection

Tests for a line-plane intersection and provides the intersection parameter.

```lua
GetLinePlaneIntersection(lineStart: vector3, lineEnd: vector3, planePoint: vector3, planeNormal: vector3, fractionOut: out number): boolean
```

## Parameters

- `lineStart` (vector3): Starting point in world coordinates.
- `lineEnd` (vector3): Endpoint in world coordinates.
- `planePoint` (vector3): A point on the plane, in the same coordinate system as the line.
- `planeNormal` (vector3): Direction perpendicular to the plane. Supply a nonzero vector.
- `fractionOut` (out number): Writable scalar giving the location along the line in endpoint units.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```
