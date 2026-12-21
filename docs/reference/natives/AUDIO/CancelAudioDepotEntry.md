---
name: CancelAudioDepotEntry
kind: native
category: AUDIO
status: stable
confidence: strong
---

# CancelAudioDepotEntry

Requests deferred cancellation of an audio entry when supported.

```lua
CancelAudioDepotEntry(audioEntry: uint32): void
```

## Parameters

- `audioEntry` (uint32): Reserved audio entry index from 0 to 31.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
CancelAudioDepotEntry(0)
```
