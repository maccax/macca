---
name: IsAudioDepotEntryReady
kind: native
category: AUDIO
status: stable
confidence: verified
---

# IsAudioDepotEntryReady

Checks whether an audio entry and its parent set are ready.

```lua
IsAudioDepotEntryReady(audioEntry: uint32): boolean
```

## Parameters

- `audioEntry` (uint32): Reserved audio entry index from 0 to 31.

## Returns

Checks whether an audio entry and its parent set are ready.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsAudioDepotEntryReady(0))
```
