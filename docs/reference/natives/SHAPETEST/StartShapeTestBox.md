---
name: StartShapeTestBox
kind: native
category: SHAPETEST
status: stable
confidence: strong
---

# StartShapeTestBox

Returns a handle for an oriented box collision test.

```lua
StartShapeTestBox(position: vector3, dimensions: vector3, rotation: vector3, rotationOrder: integer, traceFlags: integer, ignoreEntity: Entity, optionFlags: integer = 0): integer
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `dimensions` (vector3): Full size along the three box axes in metres. Use nonnegative lengths.
- `rotation` (vector3): Euler angles around the three axes, in degrees.
- `rotationOrder` (integer): Euler rotation order, 0-5. Use the order used to produce the angles. Order 2 occurs with entity rotations. Seen in the game: 2, 0.
- `traceFlags` (integer): Adds up what can be hit: 1 the world, 2 vehicles, 4 people by their outline, 8 people by their body, 16 objects, 256 plants, even a bush a car drives through; -1 everything.
- `ignoreEntity` (Entity): Entity excluded from the query, or 0 for no exclusion.
- `optionFlags` (integer): Additional collision query options. The low two bits select the mode (0-3). Higher bits are discarded. Seen in the game: 4.

## Returns

A handle for an oriented box collision test.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- what is in a box of two metres in front of the player? (-1: everything)
local me = PlayerPedId()
local test = StartShapeTestBox(GetOffsetFromEntityInWorldCoords(me, vector3(0.0, 2.0, 0.0)), vector3(2.0, 2.0, 2.0), GetEntityRotation(me, 2), 2, -1, me)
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
