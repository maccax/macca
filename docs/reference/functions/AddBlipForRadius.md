---
name: AddBlipForRadius
kind: function
category: MAP
status: stable
confidence: verified
---

# AddBlipForRadius

Shows a circle on the map.

```lua
AddBlipForRadius(x: number, y: number, z: number, radius: number): integer
```

## Parameters

- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.
- `radius` (number): Radius in metres.

## Returns

The blip.

## Notes

Client only. A vector3 can replace x, y and z. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local zone = AddBlipForRadius(120.0, -40.0, 8.0, 60.0)
SetBlipColour(zone, 1)
SetBlipAlpha(zone, 128)
```

See also: AddBlipForCoord, SetBlipColour, SetBlipAlpha
