---
name: DrawSprite
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# DrawSprite

Draws a picture on the screen, for this frame.

```lua
DrawSprite(dict: string, name: string, x: number, y: number, width: number, height: number, heading: number, r: integer, g: integer, b: integer, a: integer): void
```

## Parameters

- `dict` (string): The texture dictionary, loaded.
- `name` (string): The picture.
- `x` (number): Centre, from 0 to 1.
- `y` (number): Centre, from 0 to 1.
- `width` (number): Width, as a part of the screen.
- `height` (number): Height, as a part of the screen.
- `heading` (number): Rotation in degrees.
- `r` (integer): Red, 0 to 255.
- `g` (integer): Green, 0 to 255.
- `b` (integer): Blue, 0 to 255.
- `a` (integer): Opacity, 0 to 255.

## Returns

No return value.

## Notes

Client only. To call at every frame. The pictures of the previous game are not in the game. Those of the menus (the backgrounds, arrows, boxes, tick, lock and star of commonmenu) are drawn by Macca; the others draw nothing. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
DrawSprite('commonmenu', 'gradient_nav', 0.5, 0.5, 0.2, 0.04, 0.0, 255, 255, 255, 255)
```

See also: RequestStreamedTextureDict, DrawRect
