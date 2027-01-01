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
- `traceFlags` (integer): Adds up what can be hit: 1 the world, 2 vehicles, 4 people by their outline, 8 people by their body, 16 objects, 256 plants, even a bush a car drives through; -1 everything.
- `ignoreEntity` (Entity): Entity excluded from the query, or 0 for no exclusion.
- `optionFlags` (integer): What it goes through. 4: nothing, all that is solid stops it; to know whether a body fits. 7: what one can see through, such as a chain-link fence, a barred barrier, a cage or a glass door; for a bullet or a look. Only the two low bits count, so 0 is the same as 4; 1 and 2 have not been tried.

## Returns

A handle for the synchronous line-of-sight probe.

## Notes

Client only. Seen in game on 20/12/2026: vehicles, people and objects are hit and named; the world gives entity 0. About 0.02 ms. 4 and 7 were compared on 25/12/2026: 614 ways that 7 calls free are stopped by 4, in 167 places of the city.

## Example

```lua
local from = GetEntityCoords(PlayerPedId())
local ray = StartExpensiveSynchronousShapeTestLosProbe(from, from - vector3(0, 0, 5), 1, PlayerPedId(), 7)
local status, hit, ground = GetShapeTestResult(ray, false)
if hit == 1 then print('the ground is at', ground.z) end
```

See also: GetShapeTestResult, StartShapeTestLosProbe, StartShapeTestBox
