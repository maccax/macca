---
name: SetLightsIntensityForEntity
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetLightsIntensityForEntity

Sets the intensity of lights associated with an entity.

```lua
SetLightsIntensityForEntity(entity: Entity, intensity: number): void
```

## Parameters

- `entity` (Entity): Current world entity handle.
- `intensity` (number): Brightness or contribution multiplier for the selected effect. An upper limit is unconfirmed.

## Returns

No return value.

## Notes

Client only.

See also: DrawLightWithRange, BlockPickupObjectLight, DisableFarArtificialLights, SetLightsColorForEntity
