---
name: GetHudScreenPositionFromWorldPosition
kind: native
category: DRAW
status: stable
confidence: verified
---

# GetHudScreenPositionFromWorldPosition

Projects a world position into HUD coordinates and supplies a projection status.

```lua
GetHudScreenPositionFromWorldPosition(position: vector3): (integer, number, number)
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.

## Returns

- `status` (integer): Projection status. Zero denotes the interior case. Values 1-4 also occur for edge placement.
- `screenX` (number): Projected horizontal coordinate.
- `screenY` (number): Projected vertical coordinate.

## Notes

Client only. The HUD clamps off-screen results to an edge. Edge codes include 1 at the top, 2 at the right and 3 at the bottom. Code 4 places the point at the left. Checked in game on 19/12/2026: a car out of view on the left is brought back to the left edge with code 4.

## Example

```lua
local status, screenX, screenY = GetHudScreenPositionFromWorldPosition(GetEntityCoords(PlayerPedId()))
print(status, screenX, screenY)
```

See also: GetScreenResolution, GetAspectRatio, GetScreenCoordFromWorldCoord, IsSphereVisible
