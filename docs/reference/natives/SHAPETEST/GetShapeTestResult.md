---
name: GetShapeTestResult
kind: native
category: SHAPETEST
status: stable
confidence: verified
---

# GetShapeTestResult

Polls a shape test and fills the hit outputs when its result is ready.

```lua
GetShapeTestResult(testHandle: integer, filterHit: boolean = false): (uint32, integer, vector3, vector3, Entity)
```

## Parameters

- `testHandle` (integer): Handle returned by a shape-test creation call. Poll it while pending.
- `filterHit` (boolean): Restrict the reported entity by class. The hit is still reported.

## Returns

- `status` (uint32): Unsigned status code, 0 invalid, 1 pending, 2 completed.
- `hit` (integer): 1 for a hit, 0 for a miss. Wait for status 2.
- `point` (vector3): Impact position when hit is 1.
- `normal` (vector3): Surface normal when hit is 1.
- `entityHit` (Entity): The vehicle, person or object hit; 0 for the world.

## Notes

Client only. Status 0 means invalid or discarded, 1 pending and 2 completed. Read the hit flag first. On a confirmed hit, the point and normal are copied from the completed result. Seen in game on 20/12/2026: the point, the normal and the entity are right.

## Example

```lua
-- what is straight ahead, up to twenty metres? (-1: everything)
local me = PlayerPedId()
local test = StartShapeTestLosProbe(GetEntityCoords(me), GetOffsetFromEntityInWorldCoords(me, vector3(0.0, 20.0, 0.0)), -1, me)
CreateThread(function()
    local status, hit, at, normal, entity = GetShapeTestResult(test)
    while status == 1 do
        Wait(0)
        status, hit, at, normal, entity = GetShapeTestResult(test)
    end
    print(hit, at, entity)
end)
```

See also: StartShapeTestLosProbe, StartExpensiveSynchronousShapeTestLosProbe, StartShapeTestBox, GetWorldCoordFromScreenCoord
