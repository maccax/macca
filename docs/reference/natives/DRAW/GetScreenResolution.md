---
name: GetScreenResolution
kind: native
category: DRAW
status: experimental
confidence: guess
---

# GetScreenResolution

Writes the current render width and height in pixels.

```lua
GetScreenResolution(width: int32*, height: int32*): void
```

## Parameters

- `width` (int32*): Writable 32-bit integer receiving the render width in pixels.
- `height` (int32*): Writable 32-bit integer receiving the render height in pixels.

## Returns

No return value.

## Notes

The current Lua interface cannot marshal the required native storage.

## Example

```lua
-- The current Lua interface cannot marshal the required native storage.
```

See also: GetAspectRatio, GetHudScreenPositionFromWorldPosition, GetScreenCoordFromWorldCoord
