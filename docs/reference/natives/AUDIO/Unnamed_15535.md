---
name: Unnamed_15535
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# Unnamed_15535

Gives back a scene reserved by RequestAudioScene, and its hold on the parent scene set.

```lua
Unnamed_15535(sceneIndex: uint32): void
```

## Parameters

- `sceneIndex` (uint32): Index returned by RequestAudioScene (14170).

## Returns

No return value.

## Notes

Client only. Experimental: a server on your own PC, called by number with Macca.InvokeNative. Read in the game's code (reverse study of 18/12/2026, one call site), not yet tried in game.

## Example

```lua
-- Leaving: stop the scene, then give back the scene and its set.
StopAudioScene(scene)
Macca.InvokeNative(15535, scene)
Macca.InvokeNative(15532, sceneSet)
```

See also: RequestAudioScene, StopAudioScene, Unnamed_15532

Nobody knows its real name yet: `Unnamed_15535` is a placeholder. An idea? Open an issue.
