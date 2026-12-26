---
name: QueueAudioDepotEntryPosition
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# QueueAudioDepotEntryPosition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
QueueAudioDepotEntryPosition(audioEntry, position)
```
