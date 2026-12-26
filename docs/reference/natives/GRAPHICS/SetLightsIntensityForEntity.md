---
name: SetLightsIntensityForEntity
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetLightsIntensityForEntity

Sets the intensity of lights associated with an entity.

```lua
SetLightsIntensityForEntity(entity: Entity, intensity: number): void
```

## Parameters

- `entity` (Entity): Current world entity handle.
- `intensity` (number): Brightness or contribution multiplier for the selected effect. An upper limit is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetLightsIntensityForEntity(PlayerPedId(), 1.0)
```

See also: DrawLightWithRange, BlockPickupObjectLight, DisableFarArtificialLights, SetLightsColorForEntity
