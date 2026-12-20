---
name: SetBlipColour
kind: function
category: MAP
status: stable
confidence: verified
---

# SetBlipColour

Colours a blip, on the map and on the radar.

```lua
SetBlipColour(blip: integer, colour: integer): void
```

## Parameters

- `blip` (integer): The blip.
- `colour` (integer): A colour of the previous game from 0 to 85 (0 white, 1 red, 2 green, 3 blue, 5 yellow, 47 orange, 83 purple...), or any colour as 0xRRGGBBAA.

## Returns

No return value.

## Notes

Client only. The opacity of 0xRRGGBBAA is not used: see SetBlipAlpha. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local blip = AddBlipForCoord(120.0, -40.0, 8.0)
SetBlipSprite(blip, 'blip_activity_racing')
SetBlipColour(blip, 2) -- green
```

See also: SetBlipAlpha, GetBlipColour, SetBlipSprite
