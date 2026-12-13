---
name: GetScreenCoordFromWorldCoord
kind: native
category: DRAW
status: experimental
confidence: guess
---

# GetScreenCoordFromWorldCoord

Projects a world point onto the screen and reports projection success.

```lua
GetScreenCoordFromWorldCoord(position: vector3, screenX: float*, screenY: float*): boolean
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `screenX` (float*): Writable single-precision horizontal screen coordinate. The visible width is represented in normalized units.
- `screenY` (float*): Writable single-precision vertical screen coordinate. The visible height is represented in normalized units.

## Returns

True on a successful screen projection.

## Notes

A failed projection can write -1 to both output coordinates. The current Lua interface cannot marshal the required native storage.

## Example

```lua
-- The current Lua interface cannot marshal the required native storage.
```

See also: GetScreenResolution, GetAspectRatio, GetHudScreenPositionFromWorldPosition, IsSphereVisible
