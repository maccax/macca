---
name: GetLinePlaneIntersection
kind: native
category: MISC
status: stable
confidence: verified
---

# GetLinePlaneIntersection

Tests for a line-plane intersection and provides the intersection parameter.

```lua
GetLinePlaneIntersection(lineStart: vector3, lineEnd: vector3, planePoint: vector3, planeNormal: vector3): (boolean, number)
```

## Parameters

- `lineStart` (vector3): Starting point in world coordinates.
- `lineEnd` (vector3): Endpoint in world coordinates.
- `planePoint` (vector3): A point on the plane, in the same coordinate system as the line.
- `planeNormal` (vector3): Direction perpendicular to the plane. Supply a nonzero vector.

## Returns

- `intersects` (boolean): True for a successful query. Consume the output fields only on success.
- `fractionOut` (number): Line parameter, between 0 and 1 on the segment.

## Notes

Client only. Checked in game on 19/12/2026: a plane halfway along the segment gives 0.5.

## Example

```lua
-- has the player crossed a finish line since the last look?
local finish, across = vector3(-2031.6, -5680.0, 3.0), vector3(0.0, 1.0, 0.0)
CreateThread(function()
    local before = GetEntityCoords(PlayerPedId())
    while true do
        Wait(100)
        local now = GetEntityCoords(PlayerPedId())
        local met, part = GetLinePlaneIntersection(before, now, finish, across)
        if met and part >= 0.0 and part <= 1.0 then print('crossed') end
        before = now
    end
end)
```
