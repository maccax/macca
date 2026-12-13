---
name: GetEntityAnimCurrentTime
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# GetEntityAnimCurrentTime

Returns the current playback position of the matching animation.

```lua
GetEntityAnimCurrentTime(entity: Entity, animDict: Hash, clip: Hash): number
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `animDict` (Hash): 32-bit identifier of the animation dictionary or its clip, respectively. Use a matching pair.
- `clip` (Hash): 32-bit identifier of the animation dictionary or its clip, respectively. Use a matching pair.

## Returns

The current playback position of the matching animation.

## Notes

Experimental client call. Playback variables are clamped to 0 to 1 when available. A fallback reads the current animation task value.
