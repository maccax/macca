---
name: StartExpensiveSynchronousShapeTestLosProbe
kind: native
category: SHAPETEST
status: stable
confidence: verified
---

# StartExpensiveSynchronousShapeTestLosProbe

Casts a ray between two points and has its result at once: GetShapeTestResult answers in the same frame.

```lua
StartExpensiveSynchronousShapeTestLosProbe(startPoint: vector3, endPoint: vector3, traceFlags: integer, ignoreEntity: Entity, optionFlags: integer = 0): integer
```

## Parameters

- `startPoint` (vector3): World coordinates of the start of the segment, in metres.
- `endPoint` (vector3): World coordinates of the end of the segment, in metres.
- `traceFlags` (integer): Adds up what can be hit: 1 the world, 2 vehicles, 4 people by their outline, 8 people by their body, 16 objects, 256 probably plants; -1 everything.
- `ignoreEntity` (Entity): Entity excluded from the query, or 0 for no exclusion.
- `optionFlags` (integer): Additional collision query options. The low two bits select the mode (0-3). Higher bits are discarded. Observed values (4).

## Returns

A handle for the synchronous line-of-sight probe.

## Notes

Client only. Seen in game on 20/12/2026: vehicles, people and objects are hit and named; the world gives entity 0. About 0.02 ms.

## Example

```lua
local from = GetEntityCoords(PlayerPedId())
local ray = StartExpensiveSynchronousShapeTestLosProbe(from, from - vector3(0, 0, 5), 1, PlayerPedId(), 7)
local status, hit, ground = GetShapeTestResult(ray, false)
if hit == 1 then print('the ground is at', ground.z) end
```

See also: GetShapeTestResult, StartShapeTestLosProbe, StartShapeTestBox
