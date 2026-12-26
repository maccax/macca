---
name: IsAudioHandleActive
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# IsAudioHandleActive

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the audio handle refers to a resource still active. An empty handle returns false.

```lua
IsAudioHandleActive(audioHandle: bytes[16]): boolean
```

## Parameters

- `audioHandle` (bytes[16]): Sixteen-byte audio handle issued by the game.

## Returns

Checks whether the audio handle refers to a resource still active. An empty handle returns false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- audioHandle: sixteen-byte audio handle issued by the game
print(IsAudioHandleActive(audioHandle))
```
