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
- `intensity` (number): Brightness or contribution multiplier for the selected effect. An upper limit is unconfirmed. Observed value 1.

## Returns

No return value.

## Notes

Client only. Repeat on every frame while the effect is required. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DrawLightWithRange(GetEntityCoords(PlayerPedId()), 0, 0, 0, 1.0, 1.0)
```

See also: BlockPickupObjectLight, DisableFarArtificialLights, SetLightsColorForEntity, SetLightsIntensityForEntity
