---
name: DrawLine
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# DrawLine

Draws a line in the world, for this frame.

```lua
DrawLine(x1: number, y1: number, z1: number, x2: number, y2: number, z2: number, r: integer, g: integer, b: integer, a: integer): void
```

## Parameters

- `x1` (number): X of the start.
- `y1` (number): Y of the start.
- `z1` (number): Z of the start.
- `x2` (number): X of the end.
- `y2` (number): Y of the end.
- `z2` (number): Z of the end.
- `r` (integer): Red, 0 to 255.
- `g` (integer): Green, 0 to 255.
- `b` (integer): Blue, 0 to 255.
- `a` (integer): Opacity, 0 to 255.

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. To call at every frame. Walls, vehicles and people hide it. It is 2 cm wide. A vector3 can replace three numbers. Needs a launcher that draws in the world ([bridge-host](../../contracts/bridge-host.md#version-7), version 7): with `Macca.exe`, nothing is drawn yet, without an error. Seen in game on 20/12/2026.

## Example

```lua
-- a red line, ten metres ahead of me, for five seconds
CreateThread(function()
    local start = GetGameTimer()
    while GetGameTimer() - start < 5000 do
        local me = PlayerPedId()
        DrawLine(GetEntityCoords(me), GetOffsetFromEntityInWorldCoords(me, vector3(0.0, 10.0, 0.0)), 255, 0, 0, 255)
        Wait(0)
    end
end)
```

See also: DrawBox, DrawPoly
