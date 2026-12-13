---
name: IsScriptedConversationPlaying
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# IsScriptedConversationPlaying

Tests whether the specified scripted conversation is playing.

```lua
IsScriptedConversationPlaying(conversation: integer): boolean
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.

## Returns

True if the specified scripted conversation is playing, otherwise false.

## Notes

Client only.

See also: StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation, RestartScriptedConversation
