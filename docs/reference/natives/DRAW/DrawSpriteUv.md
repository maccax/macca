---
name: DrawSpriteUv
kind: native
category: DRAW
status: stable
confidence: strong
---

# DrawSpriteUv

Draws a picture of the game on the screen, for one frame.

```lua
DrawSpriteUv(dictionary: Hash64, texture: Hash, x: number, y: number, width: number, height: number, heading: number, red: integer, green: integer, blue: integer, alphaByte: integer, u1: number, v1: number, u2: number, v2: number): void
```

## Parameters

- `dictionary` (Hash64): Name of a dictionary of pictures, for example 'blips' (the icons of the map), or its number as a text. The names: [pictures.md](../../pictures.md).
- `texture` (Hash): Name of the picture, for example 'blip_car'.
- `x` (number): Centre of the picture, from 0 (left) to 1 (right).
- `y` (number): Centre of the picture, from 0 (top) to 1 (bottom).
- `width` (number): Part of the width of the screen.
- `height` (number): Part of the height of the screen.
- `heading` (number): Turn, in degrees.
- `red` (integer): From 0 to 255. The colour multiplies the one of the picture: a white picture takes it.
- `green` (integer): From 0 to 255.
- `blue` (integer): From 0 to 255.
- `alphaByte` (integer): From 0 (cannot be seen) to 255.
- `u1` (number): Part of the picture to show, left edge: 0 for the whole picture.
- `v1` (number): Top edge: 0.
- `u2` (number): Right edge: 1.
- `v2` (number): Bottom edge: 1.

## Returns

No return value.

## Notes

Client only, on every frame. Load the dictionary first. Seen in game on 24/12/2026. The width is a part of the screen, wider than it is high: divide by GetAspectRatio() to keep the shape of a square picture. A positive heading turns it to the left; the turn is made in parts of the screen, so a turned picture leans.

## Example

```lua
-- The car of the map, in the middle of the screen.
CreateThread(function()
    RequestStreamedTxd('blips')
    while not HasStreamedTxdLoaded('blips') do Wait(0) end
    local height = 0.1
    while true do
        DrawSpriteUv('blips', 'blip_car', 0.5, 0.5, height / GetAspectRatio(), height, 0.0, 255, 255, 255, 255, 0.0, 0.0, 1.0, 1.0)
        Wait(0)
    end
end)
```

See also: RequestStreamedTxd, HasStreamedTxdLoaded, IsTextureInDict, SetStreamedTxdAsNoLongerNeeded, DrawRectRt
