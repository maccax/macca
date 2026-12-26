---
name: ReleaseAudioScene
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# ReleaseAudioScene

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Releases a reserved audio scene and its reference to the parent scene set.

```lua
ReleaseAudioScene(sceneIndex: uint32): void
```

## Parameters

- `sceneIndex` (uint32): Reserved audio scene index, from 0 to 15.

## Returns

No return value.

## Notes

Client only. Experimental: a server on your own PC, called by number with Macca.InvokeNative. Read in the game's code (reverse study of 18/12/2026, one call site), not yet tried in game.

See also: RequestAudioScene, StopAudioScene, ReleaseAudioSceneSet
