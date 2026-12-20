---
name: AddBlipForCoord
kind: function
category: MAP
status: stable
confidence: verified
---

# AddBlipForCoord

Puts a blip on the map.

```lua
AddBlipForCoord(x: number, y: number, z: number): integer
```

## Parameters

- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.

## Returns

The blip.

## Notes

Client only. With the style blip_style_activity; change its icon with SetBlipSprite (the icons of the game have names, not numbers). A vector3 can replace x, y and z. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local blip = AddBlipForCoord(120.0, -40.0, 8.0)
SetBlipSprite(blip, 'blip_activity_racing')
SetBlipAsShortRange(blip, true)
```

See also: BlipAddForCoords, SetBlipSprite, SetBlipAsShortRange, RemoveBlip
