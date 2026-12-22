---
name: DrawPoly
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# DrawPoly

Draws a filled triangle in the world, for this frame, in one colour or fading from corner to corner.

```lua
DrawPoly(x1: number, y1: number, z1: number, x2: number, y2: number, z2: number, x3: number, y3: number, z3: number, r: integer, g: integer, b: integer, a: integer, r2: integer = r, g2: integer = g, b2: integer = b, a2: integer = a, r3: integer = r, g3: integer = g, b3: integer = b, a3: integer = a): void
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
- `r2` (integer, that of the first corner by default): Red of the second corner.
- `g2` (integer, that of the first corner by default): Green of the second corner.
- `b2` (integer, that of the first corner by default): Blue of the second corner.
- `a2` (integer, that of the first corner by default): Opacity of the second corner.
- `r3` (integer, that of the first corner by default): Red of the third corner.
- `g3` (integer, that of the first corner by default): Green of the third corner.
- `b3` (integer, that of the first corner by default): Blue of the third corner.
- `a3` (integer, that of the first corner by default): Opacity of the third corner.

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. To call at every frame. Walls, vehicles and people hide it. It shows from both sides. A vector3 can replace three numbers. Needs a launcher that draws in the world ([bridge-host](../../contracts/bridge-host.md#version-7), version 7): with `Macca.exe`, nothing is drawn yet, without an error. Seen in game on 20/12/2026.

## Example

```lua
local at = GetEntityCoords(PlayerPedId())
DrawPoly(at, at + vector3(1.0, 0.0, 0.0), at + vector3(0.0, 0.0, 2.0), 120, 80, 255, 200)
-- A glow: bright at the first corner, nothing at the two others.
DrawPoly(at, at + vector3(1.0, 0.0, 0.0), at + vector3(0.0, 0.0, 2.0), 255, 60, 60, 200, 255, 60, 60, 0, 255, 60, 60, 0)
```

See also: DrawLine, DrawBox
