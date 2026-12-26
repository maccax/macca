---
name: RestartScriptedConversation
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# RestartScriptedConversation

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Restarts the specified scripted conversation.

```lua
RestartScriptedConversation(conversation: Hash): void
```

## Parameters

- `conversation` (Hash): The conversation, by its name or its number in the game data.

## Returns

No return value.

## Notes

Client only.

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
