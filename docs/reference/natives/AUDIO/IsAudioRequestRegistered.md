---
name: IsAudioRequestRegistered
kind: native
category: AUDIO
status: experimental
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

Checks whether the audio request key is registered. Returns false if the service is unavailable.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- requestKey: audio request key
print(IsAudioRequestRegistered(requestKey))
```
