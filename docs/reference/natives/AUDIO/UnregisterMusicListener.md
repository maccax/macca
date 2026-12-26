---
name: UnregisterMusicListener
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# UnregisterMusicListener

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes the music listener with the supplied ID, whether registered by code or by record.

```lua
UnregisterMusicListener(listenerId: integer): void
```

## Parameters

- `listenerId` (integer): ID returned when the listener was registered.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
UnregisterMusicListener(listenerId)
```
