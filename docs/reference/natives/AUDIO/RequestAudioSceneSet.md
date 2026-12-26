---
name: RequestAudioSceneSet
kind: native
category: AUDIO
status: stable
confidence: strong
---

# RequestAudioSceneSet

Reserves a set of audio scenes of the game for this script; a set already reserved is shared.

```lua
RequestAudioSceneSet(sceneSetHash: Hash): integer
```

## Parameters

- `sceneSetHash` (Hash): Hash of a set of audio scenes of the game (0x46968AA2: the set whose menu scene lowers the music).

## Returns

Index of the reserved set, 0 to 3; -1 if none is free.

## Notes

Client only. Seen in game on 18/12/2026: the music was lower in the menu, then as loud as before on the race track (set 1, scene 0). Asynchronous, no success value. Three sets at most for all the resources of a player: the fourth gives -1 (in game, 25/12/2026). Reserve once per session, not at each page: releasing the scene, then the set, is still experimental.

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
