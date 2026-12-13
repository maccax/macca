---
name: StartShapeTestSweptSphere
kind: native
category: SHAPETEST
status: experimental
confidence: strong
---

# StartShapeTestSweptSphere

Returns a handle for a sphere swept between the supplied points.

```lua
StartShapeTestSweptSphere(startPoint: vector3, endPoint: vector3, radius: number, traceFlags: integer, ignoreEntity: Entity, optionFlags: integer): integer
```

## Parameters

- `startPoint` (vector3): World coordinates of the start of the segment, in metres.
- `endPoint` (vector3): World coordinates of the end of the segment, in metres.
- `radius` (number): Nonnegative distance in metres. Observed values (0.1).
- `traceFlags` (integer): Bitmask selecting collision classes to include. The complete class mapping is unconfirmed. Observed values (3, 95).
- `ignoreEntity` (Entity): Entity excluded from the query, or 0 for no exclusion.
- `optionFlags` (integer): Additional collision query options. The low two bits select the mode (0 to 3). Higher bits are discarded. Observed values (4, 7).

## Returns

A handle for a sphere swept between the supplied points.

## Notes

Client only.

See also: GetShapeTestResult, StartShapeTestLosProbe, StartExpensiveSynchronousShapeTestLosProbe
