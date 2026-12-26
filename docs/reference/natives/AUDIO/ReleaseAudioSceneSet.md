---
name: ReleaseAudioSceneSet
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# ReleaseAudioSceneSet

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Releases a reserved audio scene set. Release its scenes first.

```lua
ReleaseAudioSceneSet(sceneSetIndex: uint32): void
```

## Parameters

- `sceneSetIndex` (uint32): Reserved scene set index, from 0 to 3.

## Returns

No return value.

## Notes

Client only. Experimental: a server on your own PC, called by number with Macca.InvokeNative. Read in the game's code (reverse study of 18/12/2026, one call site), not yet tried in game.

See also: RequestAudioSceneSet, ReleaseAudioScene
