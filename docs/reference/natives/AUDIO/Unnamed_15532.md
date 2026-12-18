---
name: Unnamed_15532
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# Unnamed_15532

Gives back a scene set reserved by RequestAudioSceneSet. Release its scenes first (15535).

```lua
Unnamed_15532(sceneSetIndex: uint32): void
```

## Parameters

- `sceneSetIndex` (uint32): Index returned by RequestAudioSceneSet (13788).

## Returns

No return value.

## Notes

Client only. Experimental: a server on your own PC, called by number with Macca.InvokeNative. Read in the game's code (reverse study of 18/12/2026, one call site), not yet tried in game.

## Example

```lua
Macca.InvokeNative(15532, sceneSet)
```

See also: RequestAudioSceneSet, Unnamed_15535

Nobody knows its real name yet: `Unnamed_15532` is a placeholder. An idea? Open an issue.
