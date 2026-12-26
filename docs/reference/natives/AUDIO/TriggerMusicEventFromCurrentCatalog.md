---
name: TriggerMusicEventFromCurrentCatalog
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# TriggerMusicEventFromCurrentCatalog

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
