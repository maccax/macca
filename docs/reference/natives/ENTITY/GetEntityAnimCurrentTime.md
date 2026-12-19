---
name: GetEntityAnimCurrentTime
kind: native
category: ENTITY
status: stable
confidence: strong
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

Client only. Playback variables are clamped to 0-1 when available. A fallback reads the current animation task value. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityAnimCurrentTime(PlayerPedId(), animDict, clip))
```
