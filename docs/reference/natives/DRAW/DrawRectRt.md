---
name: DrawRectRt
kind: native
category: DRAW
status: stable
confidence: strong
---

# DrawRectRt

Draws a rectangle on the screen: plain, or filled with a movie of the game, which DrawBinkMovie does in the previous game.

```lua
DrawRectRt(renderTargetSlot: integer, x: number, y: number, width: number, height: number, heading: number, red: integer, green: integer, blue: integer, alphaByte: integer): void
```

## Parameters

- `renderTargetSlot` (integer): -1 for a plain rectangle, or the number of a movie, from SetBinkMovie, to show it.
- `x` (number): Horizontal centre in target-relative coordinates, conventionally 0-1 from left to right.
- `y` (number): Vertical centre in target-relative coordinates, conventionally 0-1 from top to bottom.
- `width` (number): Horizontal size in target-relative units. A value of 1 spans the target width.
- `height` (number): Vertical size in target-relative units. A value of 1 spans the target height.
- `heading` (number): In-plane rotation angle in degrees.
- `red` (integer): Red intensity in byte units, 0-255.
- `green` (integer): Green intensity in byte units, 0-255.
- `blue` (integer): Blue intensity in byte units, 0-255.
- `alphaByte` (integer): Opacity in byte units, 0 transparent and 255 opaque.

## Returns

No return value.

## Notes

Client only. Repeat on every frame while the effect is required. Turned and checked in game on 22/12/2026. A positive heading turns it counter-clockwise. The turn is made in fractions of the screen, so on a wide screen a turned shape leans out of square. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- client: a pink bar, leaning, for five seconds
CreateThread(function()
    local start = GetGameTimer()
    while GetGameTimer() - start < 5000 do
        DrawRectRt(-1, 0.5, 0.5, 0.25, 0.04, 30.0, 247, 86, 145, 255)
        Wait(0)
    end
end)
```

See also: SetBinkMovie, GetColorFromName, SetLightsColorForEntity, DrawSpriteUv, SetTextRenderId
