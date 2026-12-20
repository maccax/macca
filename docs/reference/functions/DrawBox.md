---
name: DrawBox
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# DrawBox

Draws a filled box in the world, for this frame.

```lua
DrawBox(x1: number, y1: number, z1: number, x2: number, y2: number, z2: number, r: integer, g: integer, b: integer, a: integer): void
```

## Parameters

- `x1` (number): X of a corner.
- `y1` (number): Y of a corner.
- `z1` (number): Z of a corner.
- `x2` (number): X of the opposite corner.
- `y2` (number): Y of the opposite corner.
- `z2` (number): Z of the opposite corner.
- `r` (integer): Red, 0 to 255.
- `g` (integer): Green, 0 to 255.
- `b` (integer): Blue, 0 to 255.
- `a` (integer): Opacity, 0 to 255.

## Returns

No return value.

## Notes

Client only. To call at every frame. Walls, vehicles and people hide it. Its sides follow the axes of the world. A vector3 can replace three numbers. Needs a launcher that draws in the world ([bridge-host](../../contracts/bridge-host.md#version-7), version 7): with `Macca.exe`, nothing is drawn yet, without an error. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local at = GetEntityCoords(PlayerPedId())
DrawBox(at - vector3(1.0, 1.0, 1.0), at + vector3(1.0, 1.0, 1.0), 255, 0, 80, 120)
```

See also: DrawMarker, DrawLine, DrawSphere
