---
name: SetAudioSceneVariableBits
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# SetAudioSceneVariableBits

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- sceneIndex: scene returned by RequestAudioScene, from 0 to 15
-- variableHash: scene variable hash
-- valueBits: 32-bit word passed without numeric conversion
SetAudioSceneVariableBits(sceneIndex, variableHash, valueBits)
```
