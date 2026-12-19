---
name: StopEntityAnim
kind: native
category: ENTITY
status: stable
confidence: probable
---

# StopEntityAnim

Stops playback of the specified animation on the entity.

```lua
StopEntityAnim(entity: Entity, animDict: Hash, clip: Hash, blendValue: number): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `animDict` (Hash): First animation key, likely the dictionary.
- `clip` (Hash): Second animation key, likely the clip.
- `blendValue` (number): Nonnegative values request a blend setting before stopping. The time scale is unconfirmed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StopEntityAnim(PlayerPedId(), animDict, clip, 1.0)
```
