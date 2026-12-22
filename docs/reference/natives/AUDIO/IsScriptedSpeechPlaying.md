---
name: IsScriptedSpeechPlaying
kind: native
category: AUDIO
status: stable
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

Client only. Seen in game on 22/12/2026: false during a conversation played without a character, even when the voice was given to this ped; ask IsScriptedConversationPlaying.

## Example

```lua
print(IsScriptedSpeechPlaying(PlayerPedId()))
```

See also: IsAnySpeechPlaying, IsPedInAnyConversation, IsAmbientSpeechPlaying, IsAmbientSpeechDisabled
