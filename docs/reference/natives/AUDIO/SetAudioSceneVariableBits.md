---
name: SetAudioSceneVariableBits
kind: native
category: AUDIO
status: stable
confidence: verified
---

# SetAudioSceneVariableBits

Sets a scene variable from its raw 32-bit representation.

```lua
SetAudioSceneVariableBits(sceneIndex: uint32, variableHash: Hash, valueBits: integer): void
```

## Parameters

- `sceneIndex` (uint32): Scene returned by RequestAudioScene, from 0 to 15.
- `variableHash` (Hash): Scene variable hash.
- `valueBits` (integer): 32-bit word passed without numeric conversion.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAudioSceneVariableBits(0, variableHash, 0)
```
