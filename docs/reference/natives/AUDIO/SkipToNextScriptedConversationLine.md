---
name: SkipToNextScriptedConversationLine
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# SkipToNextScriptedConversationLine

Advances the specified conversation to its next line.

```lua
SkipToNextScriptedConversationLine(conversation: integer): void
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.

## Returns

No direct return value.

## Notes

Client only.

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
