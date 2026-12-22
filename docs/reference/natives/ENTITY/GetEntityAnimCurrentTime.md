---
name: GetEntityAnimCurrentTime
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityAnimCurrentTime

Tells how far an animation has got.

```lua
GetEntityAnimCurrentTime(entity: Entity, animDict: Hash, clip: Hash): number
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `animDict` (Hash): 32-bit identifier of the animation dictionary or its clip, respectively. Use a matching pair.
- `clip` (Hash): 32-bit identifier of the animation dictionary or its clip, respectively. Use a matching pair.

## Returns

The progress of the animation, from 0 to 1; 0 when it is not playing.

## Notes

Client only. Checked in game on 22/12/2026, on the player's gestures.

## Example

```lua
print(GetEntityAnimCurrentTime(PlayerPedId(), animDict, clip))
```
