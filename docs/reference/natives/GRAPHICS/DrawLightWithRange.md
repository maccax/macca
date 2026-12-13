---
name: DrawLightWithRange
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# DrawLightWithRange

Draws a point light at a world position for the current frame.

```lua
DrawLightWithRange(position: vector3, red: integer, green: integer, blue: integer, range: number, intensity: number): void
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `red` (integer): Red intensity in byte units, 0 to 255.
- `green` (integer): Green intensity in byte units, 0 to 255.
- `blue` (integer): Blue intensity in byte units, 0 to 255.
- `range` (number): Light radius in world metres.
- `intensity` (number): Brightness or contribution multiplier for the selected effect. An upper limit is unconfirmed. Observed value 1.

## Returns

No return value.

## Notes

Repeat on every frame while the effect is required.

See also: BlockPickupObjectLight, DisableFarArtificialLights, SetLightsColorForEntity, SetLightsIntensityForEntity
