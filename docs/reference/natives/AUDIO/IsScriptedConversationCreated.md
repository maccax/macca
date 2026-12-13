---
name: IsScriptedConversationCreated
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# IsScriptedConversationCreated

Tests whether the scripted conversation has been created.

```lua
IsScriptedConversationCreated(conversation: integer): boolean
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.

## Returns

True if the scripted conversation has been created, otherwise false.

## Notes

Client only.

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
