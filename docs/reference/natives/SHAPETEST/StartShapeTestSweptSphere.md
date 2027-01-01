---
name: StartShapeTestSweptSphere
kind: native
category: SHAPETEST
status: stable
confidence: strong
---

# StartShapeTestSweptSphere

Returns a handle for a sphere swept between the supplied points.

```lua
StartShapeTestSweptSphere(startPoint: vector3, endPoint: vector3, radius: number, traceFlags: integer, ignoreEntity: Entity, optionFlags: integer = 0): integer
```

## Parameters

- `startPoint` (vector3): World coordinates of the start of the segment, in metres.
- `endPoint` (vector3): World coordinates of the end of the segment, in metres.
- `radius` (number): Nonnegative distance in metres. Seen in the game: 0.1.
- `traceFlags` (integer): Adds up what can be hit: 1 the world, 2 vehicles, 4 people by their outline, 8 people by their body, 16 objects, 256 plants, even a bush a car drives through; -1 everything.
- `ignoreEntity` (Entity): Entity excluded from the query, or 0 for no exclusion.
- `optionFlags` (integer): What it goes through, by the values of StartExpensiveSynchronousShapeTestLosProbe: 4, nothing; 7, what one can see through. Measured with a ray, not with this shape.

## Returns

A handle for a sphere swept between the supplied points.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- what is on the way, ten metres ahead and half a metre around? (-1: everything)
local me = PlayerPedId()
local test = StartShapeTestSweptSphere(GetEntityCoords(me), GetOffsetFromEntityInWorldCoords(me, vector3(0.0, 10.0, 0.0)), 0.5, -1, me)
CreateThread(function()
    local status, hit, at, normal, entity = GetShapeTestResult(test)
    while status == 1 do
        Wait(0)
        status, hit, at, normal, entity = GetShapeTestResult(test)
    end
    print(hit, at, entity)
end)
```

See also: GetShapeTestResult, StartShapeTestLosProbe, StartExpensiveSynchronousShapeTestLosProbe
