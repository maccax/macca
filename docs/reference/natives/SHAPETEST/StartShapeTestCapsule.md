---
name: StartShapeTestCapsule
kind: native
category: SHAPETEST
status: experimental
confidence: probable
---

# StartShapeTestCapsule

Returns a handle for a capsule collision test.

```lua
StartShapeTestCapsule(startPoint: vector3, endPoint: vector3, radius: number, traceFlags: integer, ignoreEntity: Entity, optionFlags: integer): integer
```

## Parameters

- `startPoint` (vector3): World coordinates of the start of the segment, in metres.
- `endPoint` (vector3): World coordinates of the end of the segment, in metres.
- `radius` (number): Nonnegative distance in metres.
- `traceFlags` (integer): Bitmask selecting collision classes to include. The complete class mapping is unconfirmed.
- `ignoreEntity` (Entity): Entity excluded from the query, or 0 for no exclusion.
- `optionFlags` (integer): Additional collision query options. The low two bits select the mode (0 to 3). Higher bits are discarded.

## Returns

A handle for a capsule collision test.

## Notes

Experimental client call.

See also: GetShapeTestResult, StartShapeTestLosProbe, StartExpensiveSynchronousShapeTestLosProbe
