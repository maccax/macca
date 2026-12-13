---
name: IsScriptedSpeechPlaying
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# IsScriptedSpeechPlaying

Tests whether scripted speech is playing on the ped.

```lua
IsScriptedSpeechPlaying(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.

## Returns

True if scripted speech is playing on the ped, otherwise false.

## Notes

Client only.

See also: IsAnySpeechPlaying, IsPedInAnyConversation, IsAmbientSpeechPlaying, IsAmbientSpeechDisabled
