---
name: RequestAudioScene
kind: native
category: AUDIO
status: stable
confidence: strong
---

# RequestAudioScene

Reserves an audio scene of a reserved set.

```lua
RequestAudioScene(sceneSetIndex: uint32, sceneHash: Hash): integer
```

## Parameters

- `sceneSetIndex` (uint32): Index returned by RequestAudioSceneSet.
- `sceneHash` (Hash): Hash of a scene of the set (0xDA7EEA67 of the set 0x1141A368: all the sound of the game).

## Returns

Index of the reserved scene, 0 to 15; -1 if it fails.

## Notes

Client only. Measured at the output of the PC on 20/12/2026 with the scene 0xDA7EEA67 of the set 0x1141A368: it lowers all the sound of the game, engines included. Start a scene once: started again at every frame for 3 s and stopped once, it stayed on until the end of the game. Reserve once per session: giving the scene and the set back (15535, then 15532) is still experimental. To lower the event music alone, by about 3 dB: the scene 0x30C26AEC of the set 0xD673EF4F. Other scenes measured the same way on 25/12/2026: helicopters, set 0x9EBD5F89, scene 0x2D9E0130, -16 dB; every vehicle, set 0x6645BFB9, scene 0x057F37C9, -19 dB; radio, set 0xB9DB1AB1, scene 0xCD2C2F6A, -9 dB; the whole world but the radio, set 0xEF7F5871, scene 0x0F9C8C39, -35 dB on a beach.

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
