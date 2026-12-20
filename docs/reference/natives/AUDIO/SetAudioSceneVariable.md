---
name: SetAudioSceneVariable
kind: native
category: AUDIO
status: stable
confidence: verified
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

Client only. Measured at the output of the PC on 20/12/2026: with the variable 0xE865CDE8 of the scene 0xDA7EEA67 (set 0x1141A368), the game keeps 1 - value of the amplitude: 0.40 gives -5.8 dB, 0.78 -13.0, 0.90 -23.1, 1.0 silence.

## Example

```lua
-- The general volume of the game, from 0 (silent) to 1.
local set = RequestAudioSceneSet(0x1141A368)
local scene = set >= 0 and RequestAudioScene(set, 0xDA7EEA67) or -1
if scene >= 0 then
    StartAudioScene(scene) -- once, not at every frame
    SetAudioSceneVariable(scene, 0xE865CDE8, 1.0 - 0.4) -- 40 %
end
```

See also: RequestAudioScene, StartAudioScene
