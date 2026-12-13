---
name: GetHudScreenPositionFromWorldPosition
kind: native
category: DRAW
status: experimental
confidence: guess
---

# GetHudScreenPositionFromWorldPosition

Projects a world position into HUD coordinates and supplies a projection status.

```lua
GetHudScreenPositionFromWorldPosition(position: vector3, screenX: float*, screenY: float*): integer
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `screenX` (float*): Writable single-precision horizontal screen coordinate. The visible width is represented in normalized units.
- `screenY` (float*): Writable single-precision vertical screen coordinate. The visible height is represented in normalized units.

## Returns

Projection status. Zero denotes the interior case. Values 1 to 4 also occur for edge placement.

## Notes

The HUD clamps off-screen results to an edge. Edge codes include 1 at the top, 2 at the right and 3 at the bottom. Code 4 places the point at the left. The current Lua interface cannot marshal the required native storage.

## Example

```lua
-- The current Lua interface cannot marshal the required native storage.
```

See also: GetScreenResolution, GetAspectRatio, GetScreenCoordFromWorldCoord, IsSphereVisible
