---
name: IsPedInAnyConversation
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# IsPedInAnyConversation

Tests whether the ped participates in a conversation under the selected filter.

```lua
IsPedInAnyConversation(ped: Ped, conversationFilter: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `conversationFilter` (boolean): False checks the participant list. True also requires the participant’s activity flag. The exact gameplay meaning of that flag is unresolved.

## Returns

True when the ped passes the selected membership test.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: IsAnySpeechPlaying, IsScriptedSpeechPlaying, IsAmbientSpeechPlaying, IsAmbientSpeechDisabled
