---
name: ChangeAudioSceneInSet
kind: native
category: AITRANSPORT
status: stable
confidence: strong
---

# ChangeAudioSceneInSet

Queues a change to another audio scene in the same set. The update may start the scene or stop the active scene if the key is missing.

```lua
ChangeAudioSceneInSet(sceneIndex: uint32, sceneHash: Hash): void
```

## Parameters

- `sceneIndex` (uint32): Reserved scene index from 0 to 15.
- `sceneHash` (Hash): Key of the new scene in the same scene set.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ChangeAudioSceneInSet(0, sceneHash)
```
