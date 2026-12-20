---
name: DrawRect
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# DrawRect

Draws a rectangle on the screen, for this frame.

```lua
DrawRect(x: number, y: number, width: number, height: number, r: integer, g: integer, b: integer, a: integer): void
```

## Parameters

- `x` (number): Centre, from 0 (left) to 1 (right).
- `y` (number): Centre, from 0 (top) to 1 (bottom).
- `width` (number): Width, as a part of the screen.
- `height` (number): Height, as a part of the screen.
- `r` (integer): Red, 0 to 255.
- `g` (integer): Green, 0 to 255.
- `b` (integer): Blue, 0 to 255.
- `a` (integer): Opacity, 0 to 255.

## Returns

No return value.

## Notes

Client only. To call at every frame. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
CreateThread(function()
    while true do
        DrawRect(0.5, 0.95, 0.2, 0.02, 0, 0, 0, 160)
        Wait(0)
    end
end)
```

See also: DrawRectRt
