---
name: IsPedInCurrentConversation
kind: native
category: AUDIO
status: stable
confidence: verified
---

# IsPedInCurrentConversation

Checks whether the ped participates in the specified conversation.

```lua
IsPedInCurrentConversation(conversation: integer, ped: Ped, conversationFilter: boolean = false): boolean
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.
- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `conversationFilter` (boolean): Conversation membership filter. Both states occur. Which participants it includes remains unconfirmed. Observed examples include false.

## Returns

True if the ped participates in the specified conversation, otherwise false.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedInCurrentConversation(0, PlayerPedId()))
```

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
