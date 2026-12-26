---
name: QueueAudioDepotEntryEntity
kind: native
category: AUDIO
status: stable
confidence: strong
---

# QueueAudioDepotEntryEntity

Adds an entity to the audio entry queue if space is available.

```lua
QueueAudioDepotEntryEntity(audioEntry: uint32, entity: Entity): void
```

## Parameters

- `audioEntry` (uint32): Entry returned by RequestAudioDepotEntry, from 0 to 31.
- `entity` (Entity): Live world entity.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
QueueAudioDepotEntryEntity(0, PlayerPedId())
```
