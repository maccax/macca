---
name: QueueAudioDepotEntryEntityStop
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# QueueAudioDepotEntryEntityStop

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Queues a stop request for the audio entry on this entity.

```lua
QueueAudioDepotEntryEntityStop(audioEntry: uint32, entity: Entity): void
```

## Parameters

- `audioEntry` (uint32): Entry returned by RequestAudioDepotEntry, from 0 to 31.
- `entity` (Entity): Live world entity.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- audioEntry: entry returned by RequestAudioDepotEntry, from 0 to 31
QueueAudioDepotEntryEntityStop(audioEntry, PlayerPedId())
```
