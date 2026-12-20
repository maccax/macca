---
name: DrawPoly
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# DrawPoly

Draws a filled triangle in the world, for this frame.

```lua
DrawPoly(x1: number, y1: number, z1: number, x2: number, y2: number, z2: number, x3: number, y3: number, z3: number, r: integer, g: integer, b: integer, a: integer): void
```

## Parameters

- `x1` (number): X of the first corner.
- `y1` (number): Y of the first corner.
- `z1` (number): Z of the first corner.
- `x2` (number): X of the second corner.
- `y2` (number): Y of the second corner.
- `z2` (number): Z of the second corner.
- `x3` (number): X of the third corner.
- `y3` (number): Y of the third corner.
- `z3` (number): Z of the third corner.
- `r` (integer): Red, 0 to 255.
- `g` (integer): Green, 0 to 255.
- `b` (integer): Blue, 0 to 255.
- `a` (integer): Opacity, 0 to 255.

## Returns

No return value.

## Notes

Client only. To call at every frame. Walls, vehicles and people hide it. It shows from both sides. A vector3 can replace three numbers. Needs a launcher that draws in the world ([bridge-host](../../contracts/bridge-host.md#version-7), version 7): with `Macca.exe`, nothing is drawn yet, without an error. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local at = GetEntityCoords(PlayerPedId())
DrawPoly(at, at + vector3(1.0, 0.0, 0.0), at + vector3(0.0, 0.0, 2.0), 120, 80, 255, 200)
```

See also: DrawMarker, DrawLine, DrawBox
