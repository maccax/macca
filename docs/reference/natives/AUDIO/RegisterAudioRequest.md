---
name: RegisterAudioRequest
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# RegisterAudioRequest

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
