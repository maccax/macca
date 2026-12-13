---
name: StopEntityAnim
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# StopEntityAnim

Stops playback of the specified animation on the entity.

```lua
StopEntityAnim(entity: Entity, animDict: Hash, clip: Hash, blendValue: number): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `animDict` (Hash): 32-bit identifier of the animation dictionary or its clip, respectively. Use a matching pair.
- `clip` (Hash): 32-bit identifier of the animation dictionary or its clip, respectively. Use a matching pair.
- `blendValue` (number): Nonnegative values request a blend setting before stopping. The time scale is unconfirmed.

## Returns

No return value.

## Notes

Experimental client call.
