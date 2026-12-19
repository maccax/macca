---
name: GetScreenResolution
kind: native
category: DRAW
status: stable
confidence: verified
---

# GetScreenResolution

Writes the current render width and height in pixels.

```lua
GetScreenResolution(): (integer, integer)
```

## Returns

- `width` (integer): Width in pixels.
- `height` (integer): Height in pixels.

## Notes

Client only. Checked in game on 19/12/2026: the size of the game picture, 3840 by 2160.

## Example

```lua
local width, height = GetScreenResolution()
print(width, height)
```

See also: GetAspectRatio, GetHudScreenPositionFromWorldPosition, GetScreenCoordFromWorldCoord
