---
name: IsAmbientSpeechDisabled
kind: native
category: AUDIO
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsAmbientSpeechDisabled(PlayerPedId()))
```

See also: IsAnySpeechPlaying, IsPedInAnyConversation, IsScriptedSpeechPlaying, IsAmbientSpeechPlaying
