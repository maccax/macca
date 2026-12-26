---
name: Unnamed_15537
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# Unnamed_15537

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Links an entity to an audio scene by a second path. The exact effect is still to be confirmed.

```lua
Unnamed_15537(sceneIndex: uint32, entity: Entity): void
```

## Parameters

- `sceneIndex` (uint32): Index returned by RequestAudioScene (14170).
- `entity` (Entity): The entity to link.

## Returns

No return value.

## Notes

Client only. Experimental: a server on your own PC, called by number with Macca.InvokeNative. Read in the game's code (reverse study of 18/12/2026, one call site), not yet tried in game.

See also: StartAudioSceneWithEntity

Nobody knows its real name yet: `Unnamed_15537` is a placeholder. An idea? Open an issue.
