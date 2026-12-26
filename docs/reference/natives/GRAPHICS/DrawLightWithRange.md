---
name: DrawLightWithRange
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# DrawLightWithRange

Draws a point light at a world position for the current frame.

```lua
DrawLightWithRange(position: vector3, red: integer, green: integer, blue: integer, range: number, intensity: number): void
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `red` (integer): Red intensity in byte units, 0-255.
- `green` (integer): Green intensity in byte units, 0-255.
- `blue` (integer): Blue intensity in byte units, 0-255.
- `range` (number): Light radius in world metres.
- `intensity` (number): Brightness or contribution multiplier for the selected effect. An upper limit is not confirmed yet. Seen in the game: 1.

## Returns

No return value.

## Notes

Client only. Repeat on every frame while the effect is required. Seen in game on 20/12/2026.

## Example

```lua
-- a pink light on the player, drawn at every frame
CreateThread(function()
    while true do
        DrawLightWithRange(GetEntityCoords(PlayerPedId()), 247, 86, 145, 8.0, 5.0)
        Wait(0)
    end
end)
```

See also: BlockPickupObjectLight, DisableFarArtificialLights, SetLightsColorForEntity, SetLightsIntensityForEntity
