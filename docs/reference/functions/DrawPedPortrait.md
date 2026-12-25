---
name: DrawPedPortrait
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# DrawPedPortrait

Draws a portrait on the screen, for this frame.

```lua
DrawPedPortrait(portrait: integer, x: number, y: number, width: number, height: number, alpha: integer = 255): boolean
```

## Parameters

- `portrait` (integer): The number CreatePedPortrait gave.
- `x` (number): The middle of the picture across the screen, 0 to 1.
- `y` (number): The middle of the picture down the screen, 0 to 1.
- `width` (number): Its width, as a part of the screen. For a square, the height divided by GetAspectRatio().
- `height` (number): Its height, as a part of the screen.
- `alpha` (integer): Opacity, 0 to 255.

## Returns

true when it is drawn. false when this portrait does not exist, or no longer.

## Notes

Client only. To call at every frame. Web pages are shown above it: leave a hole in your page where the portrait goes. Since Macca 0.7.2.

## Example

```lua
-- under a web page: leave a transparent square in the page, and draw the portrait behind it
local portrait, frame = 0, nil
RegisterNUICallback('frame', function(data, answer) -- the page gives the place of its square, in parts of the window
    frame = data
    answer({})
end)
CreateThread(function()
    portrait = CreatePedPortrait(PlayerPedId(), 'friendly')
    while portrait ~= 0 do
        if frame then DrawPedPortrait(portrait, frame.x + frame.width / 2, frame.y + frame.height / 2, frame.width, frame.height) end
        Wait(0)
    end
end)
```

See also: CreatePedPortrait, DeletePedPortrait, DrawSpriteUv
