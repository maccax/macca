---
name: IsAnySpeechPlaying
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# IsAnySpeechPlaying

Tests whether the ped is speaking, including ambient and scripted speech.

```lua
IsAnySpeechPlaying(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.

## Returns

True if the ped is speaking, including ambient and scripted speech, otherwise false.

## Notes

Client only.

See also: IsPedInAnyConversation, IsScriptedSpeechPlaying, IsAmbientSpeechPlaying, IsAmbientSpeechDisabled
