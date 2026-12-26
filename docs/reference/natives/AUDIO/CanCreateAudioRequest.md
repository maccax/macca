---
name: CanCreateAudioRequest
kind: native
category: AUDIO
status: stable
confidence: strong
---

# CanCreateAudioRequest

Checks whether an audio request can be created for this key. Returns false if the pool is full.

```lua
CanCreateAudioRequest(requestKey: Hash): boolean
```

## Parameters

- `requestKey` (Hash): Audio request key.

## Returns

True if an audio request can be created for the key, false if the pool is full.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CanCreateAudioRequest(requestKey))
```
