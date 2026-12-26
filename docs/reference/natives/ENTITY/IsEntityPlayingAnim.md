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
- `animFlags` (integer): Playback search mask. Bit 0 enables checking the two supported task branches. Seen in the game: 1.

## Returns

True if the entity is playing the specified animation clip.

## Notes

Client only. Checked in game on 22/12/2026 with 1 as the last argument, on the player and on the others. It can be true for one frame before the game cancels the animation: GetEntityAnimCurrentTime tells if it moves.

## Example

```lua
-- is the player nodding?
local dict, clip = 'gameplay@gestures@amb@jason@standing', 'j_greet_nod_001'
print(IsEntityPlayingAnim(PlayerPedId(), dict, clip, 0))
```
