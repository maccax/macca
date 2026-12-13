---
name: StartExpensiveSynchronousShapeTestLosProbe
kind: native
category: SHAPETEST
status: experimental
confidence: strong
---

# StartExpensiveSynchronousShapeTestLosProbe

Returns a handle for the synchronous line-of-sight probe.

```lua
StartExpensiveSynchronousShapeTestLosProbe(startPoint: vector3, endPoint: vector3, traceFlags: integer, ignoreEntity: Entity, optionFlags: integer): integer
```

## Parameters

- `startPoint` (vector3): World coordinates of the start of the segment, in metres.
- `endPoint` (vector3): World coordinates of the end of the segment, in metres.
- `traceFlags` (integer): Bitmask selecting collision classes to include. The complete class mapping is unconfirmed. Observed values (81).
- `ignoreEntity` (Entity): Entity excluded from the query, or 0 for no exclusion.
- `optionFlags` (integer): Additional collision query options. The low two bits select the mode (0 to 3). Higher bits are discarded. Observed values (4).

## Returns

A handle for the synchronous line-of-sight probe.

## Notes

Client only.

See also: GetShapeTestResult, StartShapeTestLosProbe, StartShapeTestBox
