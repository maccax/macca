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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsScriptedSpeechPlaying(PlayerPedId()))
```

See also: IsAnySpeechPlaying, IsPedInAnyConversation, IsAmbientSpeechPlaying, IsAmbientSpeechDisabled
