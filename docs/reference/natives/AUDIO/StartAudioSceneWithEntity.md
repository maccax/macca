---
name: StartAudioSceneWithEntity
kind: native
category: AUDIO
status: stable
confidence: strong
---

# StartAudioSceneWithEntity

Requests an audio scene start with an entity. If the entity cannot be found, the scene starts normally.

```lua
StartAudioSceneWithEntity(sceneIndex: uint32, entity: Entity): void
```

## Parameters

- `sceneIndex` (uint32): Reserved audio scene index, from 0 to 15.
- `entity` (Entity): Handle of the entity to link to the scene.

## Returns

No return value.

## Notes

Client only. Read in the game's code (reverse study of 18/12/2026, one call site), not yet tried in game. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Macca stops it when your resource stops, as many times as it was started.

## Example

```lua
StartAudioSceneWithEntity(0, PlayerPedId())
```

See also: Unnamed_15537
