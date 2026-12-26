---
name: TriggerMusicEventFromCurrentCatalog
kind: native
category: AUDIO
status: stable
confidence: strong
---

# TriggerMusicEventFromCurrentCatalog

Requests a music event from the active catalog. An unknown hash is ignored.

```lua
TriggerMusicEventFromCurrentCatalog(eventHash: Hash): void
```

## Parameters

- `eventHash` (Hash): Hash of an event in the current music catalog.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TriggerMusicEventFromCurrentCatalog(eventHash)
```
