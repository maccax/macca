---
name: ReleaseAudioDepotSet
kind: native
category: AUDIO
status: stable
confidence: strong
---

# ReleaseAudioDepotSet

Releases a reservation for an audio depot set. Invalid and empty slots are ignored.

```lua
ReleaseAudioDepotSet(audioSet: uint32): void
```

## Parameters

- `audioSet` (uint32): Reserved audio set index from 0 to 15.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleaseAudioDepotSet(0)
```
