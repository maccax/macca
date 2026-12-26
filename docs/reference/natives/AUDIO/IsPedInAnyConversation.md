---
name: IsPedInAnyConversation
kind: native
category: AUDIO
status: stable
confidence: verified
---

# IsPedInAnyConversation

Tests whether the ped participates in a conversation under the selected filter.

```lua
IsPedInAnyConversation(ped: Ped, conversationFilter: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `conversationFilter` (boolean): False checks the participant list. True also requires the participant's activity flag. The exact gameplay meaning of that flag is not known yet.

## Returns

True when the ped passes the selected membership test.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedInAnyConversation(PlayerPedId(), true))
```

See also: IsAnySpeechPlaying, IsScriptedSpeechPlaying, IsAmbientSpeechPlaying, IsAmbientSpeechDisabled
