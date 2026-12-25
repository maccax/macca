---
name: HasCollisionLoadedAroundPosition
kind: native
category: ENTITY
status: stable
confidence: strong
---

# HasCollisionLoadedAroundPosition

Tests whether world collision data is loaded around the supplied point.

```lua
HasCollisionLoadedAroundPosition(position: vector3): boolean
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.

## Returns

True if world collision data is loaded around the supplied point.

## Notes

Client only. Ask for it with RequestCollisionAtCoord, then wait a few frames: far from the player it takes a moment. It can say true too early: after a long jump, in game on 25/12/2026, it did so in 20 to 60 ms while a ray still went through the ground, which came 0.4 to 3.2 s later. To be sure, wait for a ray that hits.

## Example

```lua
-- Move the player far away, and wait for the ground to be really there.
local function goTo(to)
    SetEntityCoords(PlayerPedId(), to.x, to.y, to.z)
    FreezeEntityPosition(PlayerPedId(), true)
    local limit = GetGameTimer() + 10000
    local state, hit = 0, 0
    while hit ~= 1 and GetGameTimer() < limit do
        RequestCollisionAtCoord(to)
        Wait(0)
        local test = StartExpensiveSynchronousShapeTestLosProbe(to + vector3(0.0, 0.0, 1.0), to - vector3(0.0, 0.0, 5.0), 511, PlayerPedId(), 7)
        state, hit = GetShapeTestResult(test)
    end
    FreezeEntityPosition(PlayerPedId(), false)
    return hit == 1
end
CreateThread(function() print('ground:', goTo(vector3(-6723.4, 2208.4, 18.6))) end)
```
