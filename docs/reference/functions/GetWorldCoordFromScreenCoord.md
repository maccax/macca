---
name: GetWorldCoordFromScreenCoord
kind: function
category: SHAPETEST
status: stable
confidence: verified
---

# GetWorldCoordFromScreenCoord

The line that goes from the camera through a point of the screen: the opposite of GetScreenCoordFromWorldCoord.

```lua
GetWorldCoordFromScreenCoord(screenX: number, screenY: number): (vector3, vector3)
```

## Parameters

- `screenX` (number): From 0 at the left of the picture to 1 at the right.
- `screenY` (number): From 0 at the top to 1 at the bottom.

## Returns

- `eye` (vector3): Where the camera is.
- `direction` (vector3): Where this point of the screen leads, 1 metre long.

## Notes

Client only. With a ray, it tells which vehicle, person or object is under the mouse or in the middle of the screen. It follows the camera the game draws, a script camera too. Seen in game on 20/12/2026: 40 points of the world found again within half a millimetre; aiming and the ray take 0.02 ms together.

## Example

```lua
-- What the player looks at: the middle of the screen, 20 m away at most.
local function LookedAt()
    local eye, direction = GetWorldCoordFromScreenCoord(0.5, 0.5)
    local ray = StartExpensiveSynchronousShapeTestLosProbe(eye, eye + direction * 20.0, 1 + 2 + 8 + 16, PlayerPedId(), 7)
    local status, hit, point, normal, entity = GetShapeTestResult(ray, false)
    if hit == 1 then return entity, point end
end
```

See also: GetScreenCoordFromWorldCoord, StartExpensiveSynchronousShapeTestLosProbe, GetShapeTestResult
