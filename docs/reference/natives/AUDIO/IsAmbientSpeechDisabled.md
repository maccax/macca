---
name: IsAmbientSpeechDisabled
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# IsAmbientSpeechDisabled

Reports whether ambient speech is suppressed for the ped.

```lua
IsAmbientSpeechDisabled(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.

## Returns

True if ambient speech is suppressed for the ped, otherwise false.

## Notes

Client only.

See also: IsAnySpeechPlaying, IsPedInAnyConversation, IsScriptedSpeechPlaying, IsAmbientSpeechPlaying
