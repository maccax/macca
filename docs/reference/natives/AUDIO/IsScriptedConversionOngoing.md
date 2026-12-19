---
name: IsScriptedConversionOngoing
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# IsScriptedConversionOngoing

Tells whether a conversation is paused and ready to start again.

```lua
IsScriptedConversionOngoing(conversation: integer): boolean
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.

## Returns

true when the conversation is paused and can start again, otherwise false; false while it plays.

## Notes

Client only.

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
