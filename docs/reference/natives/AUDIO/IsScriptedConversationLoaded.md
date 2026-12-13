---
name: IsScriptedConversationLoaded
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# IsScriptedConversationLoaded

Reports whether a scripted conversation has advanced to a loaded state.

```lua
IsScriptedConversationLoaded(conversation: integer): boolean
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.

## Returns

True if a scripted conversation has advanced to a loaded state, otherwise false.

## Notes

Client only.

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
