---
name: IsScriptedConversionOngoing
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# IsScriptedConversionOngoing

Tests whether the scripted conversation is still in progress.

```lua
IsScriptedConversionOngoing(conversation: integer): boolean
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.

## Returns

True if the scripted conversation is still in progress, otherwise false.

## Notes

Client only.

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
