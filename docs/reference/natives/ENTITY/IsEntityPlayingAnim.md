---
name: IsEntityPlayingAnim
kind: native
category: ENTITY
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityPlayingAnim(PlayerPedId(), animDict, clip, 0))
```
