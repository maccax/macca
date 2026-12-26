---
name: IsAudioRequestRegistered
kind: native
category: AUDIO
status: stable
confidence: strong
---

# IsAudioRequestRegistered

Checks whether the audio request key is registered. Returns false if the service is unavailable.

```lua
IsAudioRequestRegistered(requestKey: Hash): boolean
```

## Parameters

- `requestKey` (Hash): Audio request key.

## Returns

True if the audio request key is registered, false if the service is unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsAudioRequestRegistered(requestKey))
```
