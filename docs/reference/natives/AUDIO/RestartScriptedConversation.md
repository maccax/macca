---
name: RestartScriptedConversation
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# RestartScriptedConversation

Restarts the specified scripted conversation.

```lua
RestartScriptedConversation(conversation: Hash): void
```

## Parameters

- `conversation` (Hash): The conversation, by its name or its number in the game data.

## Returns

No direct return value.

## Notes

Client only.

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
