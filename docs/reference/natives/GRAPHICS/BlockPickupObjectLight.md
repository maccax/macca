---
name: BlockPickupObjectLight
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# BlockPickupObjectLight

Blocks the pickup light. With a direct object reference, unblocking also depends on its current light mode.

```lua
BlockPickupObjectLight(pickup: Entity, enabled: boolean): void
```

## Parameters

- `pickup` (Entity): World reference to the pickup object.
- `enabled` (boolean): True blocks the pickup light and false releases the block.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- pickup: what CreatePickup gave.
BlockPickupObjectLight(pickup, true)
```

See also: DrawLightWithRange, DisableFarArtificialLights, SetLightsColorForEntity, SetLightsIntensityForEntity
