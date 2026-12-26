---
name: QueueAudioDepotEntryPositionStart
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# QueueAudioDepotEntryPositionStart

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Queues a request to start an audio entry at a position.

```lua
QueueAudioDepotEntryPositionStart(audioEntry: uint32, position: vector3): void
```

## Parameters

- `audioEntry` (uint32): Entry returned by RequestAudioDepotEntry, from 0 to 31.
- `position` (vector3): World position along the three axes.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- audioEntry: entry returned by RequestAudioDepotEntry, from 0 to 31
QueueAudioDepotEntryPositionStart(audioEntry, GetEntityCoords(PlayerPedId()))
```
