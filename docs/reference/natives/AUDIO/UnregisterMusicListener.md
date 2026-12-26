---
name: UnregisterMusicListener
kind: native
category: AUDIO
status: stable
confidence: strong
---

# UnregisterMusicListener

Removes the music listener with the supplied ID, whether registered by code or by record.

```lua
UnregisterMusicListener(listenerId: integer): void
```

## Parameters

- `listenerId` (integer): ID returned when the listener was registered.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UnregisterMusicListener(0)
```
