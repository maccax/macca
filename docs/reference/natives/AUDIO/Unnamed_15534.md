---
name: Unnamed_15534
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# Unnamed_15534

Sets a variable of an audio scene to a number.

```lua
Unnamed_15534(sceneIndex: uint32, variableHash: Hash, value: number): void
```

## Parameters

- `sceneIndex` (uint32): Index returned by RequestAudioScene (14170).
- `variableHash` (Hash): Hash of a variable of the scene (apply (0xE865CDE8) for the menu scene of the research).
- `value` (number): Value, applied at the next audio update.

## Returns

No return value.

## Notes

Client only. Experimental: a server on your own PC, called by number with Macca.InvokeNative. Read in the game's code (reverse study of 18/12/2026, one call site), not yet tried in game.

## Example

```lua
Macca.InvokeNative(15534, scene, GetHashKey('apply'), 1.0)
```

See also: StartAudioScene, Unnamed_15538

Nobody knows its real name yet: `Unnamed_15534` is a placeholder. An idea? Open an issue.
