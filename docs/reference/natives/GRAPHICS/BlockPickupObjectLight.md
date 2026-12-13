---
name: BlockPickupObjectLight
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# BlockPickupObjectLight

Controls whether a pickup object emits its light.

```lua
BlockPickupObjectLight(pickup: Entity, enabled: boolean): void
```

## Parameters

- `pickup` (Entity): World reference to the pickup object.
- `enabled` (boolean): True blocks the pickup light and false releases the block.

## Returns

No return value.

## Notes

Client only.

See also: DrawLightWithRange, DisableFarArtificialLights, SetLightsColorForEntity, SetLightsIntensityForEntity
