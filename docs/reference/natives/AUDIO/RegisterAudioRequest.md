---
name: RegisterAudioRequest
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# RegisterAudioRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Registers an audio request under a free key. An existing key keeps its association.

```lua
RegisterAudioRequest(requestKey: Hash, request: int64): void
```

## Parameters

- `requestKey` (Hash): Audio request key.
- `request` (int64): Valid reference returned by creation.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- requestKey: audio request key
-- request: valid reference returned by creation
RegisterAudioRequest(requestKey, request)
```
