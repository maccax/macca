---
name: SetAudioSceneVariable
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SetAudioSceneVariable

Sets a numeric variable on an audio scene.

```lua
SetAudioSceneVariable(sceneIndex: uint32, variableHash: Hash, value: number): void
```

## Parameters

- `sceneIndex` (uint32): Reserved audio scene index, from 0 to 15.
- `variableHash` (Hash): Key of the variable in the scene.
- `value` (number): New floating-point value for the variable.

## Returns

No return value.

## Notes

Client only. Read in the game's code (reverse study of 18/12/2026, one call site), not yet tried in game. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAudioSceneVariable(0, variableHash, 1.0)
```

See also: StartAudioScene, Unnamed_15538
