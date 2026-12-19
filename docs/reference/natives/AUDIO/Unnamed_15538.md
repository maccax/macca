---
name: Unnamed_15538
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# Unnamed_15538

Sets a variable of an audio scene from raw 32-bit bits.

```lua
Unnamed_15538(sceneIndex: uint32, variableHash: Hash, valueBits: integer): void
```

## Parameters

- `sceneIndex` (uint32): Index returned by RequestAudioScene (14170).
- `variableHash` (Hash): Hash of a variable of the scene.
- `valueBits` (integer): The 32 bits of the value, passed unchanged.

## Returns

No return value.

## Notes

Client only. Experimental: a server on your own PC, called by number with Macca.InvokeNative. Read in the game's code (reverse study of 18/12/2026, one call site), not yet tried in game.

See also: SetAudioSceneVariable

Nobody knows its real name yet: `Unnamed_15538` is a placeholder. An idea? Open an issue.
