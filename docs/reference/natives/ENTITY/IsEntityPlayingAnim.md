---
name: IsEntityPlayingAnim
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityPlayingAnim

Tests whether the entity is playing the specified animation clip.

```lua
IsEntityPlayingAnim(entity: Entity, animDict: Hash, clip: Hash, animFlags: integer): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `animDict` (Hash): 32-bit identifier of the animation dictionary or its clip, respectively. Use a matching pair.
- `clip` (Hash): 32-bit identifier of the animation dictionary or its clip, respectively. Use a matching pair.
- `animFlags` (integer): Playback search mask. Bit 0 enables checking the two supported task branches. Observed values (1).

## Returns

True if the entity is playing the specified animation clip.

## Notes

Client only.
