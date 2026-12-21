---
name: TriggerMusicEventFromCurrentCatalog
kind: native
category: AUDIO
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
TriggerMusicEventFromCurrentCatalog(eventHash)
```
