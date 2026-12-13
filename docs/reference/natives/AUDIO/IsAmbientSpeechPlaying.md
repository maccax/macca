---
name: IsAmbientSpeechPlaying
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# IsAmbientSpeechPlaying

Tests whether ambient speech is playing on the ped.

```lua
IsAmbientSpeechPlaying(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.

## Returns

True if ambient speech is playing on the ped, otherwise false.

## Notes

Client only.

See also: IsAnySpeechPlaying, IsPedInAnyConversation, IsScriptedSpeechPlaying, IsAmbientSpeechDisabled
