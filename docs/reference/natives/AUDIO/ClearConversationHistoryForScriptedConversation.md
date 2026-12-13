---
name: ClearConversationHistoryForScriptedConversation
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# ClearConversationHistoryForScriptedConversation

Clears the recorded history for one scripted conversation.

```lua
ClearConversationHistoryForScriptedConversation(conversation: integer): void
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.

## Returns

No direct return value.

## Notes

Client only.
