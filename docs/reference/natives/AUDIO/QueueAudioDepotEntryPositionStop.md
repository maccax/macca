---
name: QueueAudioDepotEntryPositionStop
kind: native
category: AUDIO
status: stable
confidence: strong
---

# QueueAudioDepotEntryPositionStop

Queues a request to stop an audio entry at a position.

```lua
QueueAudioDepotEntryPositionStop(audioEntry: uint32, position: vector3): void
```

## Parameters

- `audioEntry` (uint32): Entry returned by RequestAudioDepotEntry, from 0 to 31.
- `position` (vector3): World position along the three axes.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
QueueAudioDepotEntryPositionStop(0, GetEntityCoords(PlayerPedId()))
```
