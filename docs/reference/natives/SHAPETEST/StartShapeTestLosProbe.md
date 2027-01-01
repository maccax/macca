---
name: StartShapeTestLosProbe
kind: native
category: SHAPETEST
status: stable
confidence: strong
---

# StartShapeTestLosProbe

Returns a handle for the line-of-sight shape test between the two points.

```lua
StartShapeTestLosProbe(startPoint: vector3, endPoint: vector3, traceFlags: integer, ignoreEntity: Entity, optionFlags: integer = 0): integer
```

## Parameters

- `startPoint` (vector3): World coordinates of the start of the segment, in metres.
- `endPoint` (vector3): World coordinates of the end of the segment, in metres.
- `traceFlags` (integer): Adds up what can be hit: 1 the world, 2 vehicles, 4 people by their outline, 8 people by their body, 16 objects, 256 plants, even a bush a car drives through; -1 everything.
- `ignoreEntity` (Entity): Entity excluded from the query, or 0 for no exclusion.
- `optionFlags` (integer): What it goes through. 4: nothing, all that is solid stops it; to know whether a body fits. 7: what one can see through, such as a chain-link fence, a barred barrier, a cage or a glass door; for a bullet or a look. Only the two low bits count, so 0 is the same as 4; 1 and 2 have not been tried.

## Returns

A handle for the line-of-sight shape test between the two points.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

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

See also: GetShapeTestResult, StartExpensiveSynchronousShapeTestLosProbe, StartShapeTestBox
