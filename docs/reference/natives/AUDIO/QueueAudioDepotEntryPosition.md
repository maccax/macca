---
name: QueueAudioDepotEntryPosition
kind: native
category: AUDIO
status: stable
confidence: strong
---

# QueueAudioDepotEntryPosition

Queues a position on a compatible audio entry. Up to five positions can be pending.

```lua
QueueAudioDepotEntryPosition(audioEntry: uint32, position: vector3): void
```

## Parameters

- `audioEntry` (uint32): Reserved audio entry index from 0 to 31.
- `position` (vector3): World position.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
QueueAudioDepotEntryPosition(0, GetEntityCoords(PlayerPedId()))
```
