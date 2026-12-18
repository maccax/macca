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
- `sceneHash` (Hash): Hash of a scene of the set (0x2DFD0F0C: the menu scene, about -6 dB on the music with a 5 s fade).

## Returns

Index of the reserved scene, 0 to 15; -1 if it fails.

## Notes

Client only. Seen in game on 18/12/2026: music heard lower in the menu and back on the track (set 1, scene 0). Asynchronous, no success value. Reserve once per session, not at each page: giving the scene and the set back (15535, then 15532) is still experimental.

## Example

```lua
-- Lower the music by about 6 dB in a menu (5 s fade), give it back on the track.
local set = RequestAudioSceneSet(0x46968AA2)
local scene = set >= 0 and RequestAudioScene(set, 0x2DFD0F0C) or -1
if scene >= 0 then
    StartAudioScene(scene) -- in the menu
    -- ...
    StopAudioScene(scene) -- on the track
end
```
