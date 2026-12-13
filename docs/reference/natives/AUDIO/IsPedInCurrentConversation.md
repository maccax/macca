---
name: IsPedInCurrentConversation
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# IsPedInCurrentConversation

Checks whether the ped participates in the specified conversation.

```lua
IsPedInCurrentConversation(conversation: integer, ped: Ped, conversationFilter: boolean): boolean
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.
- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `conversationFilter` (boolean): Conversation membership filter. Both states occur. Which participants it includes remains unconfirmed. Observed examples include false.

## Returns

True if the ped participates in the specified conversation, otherwise false.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
