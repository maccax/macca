---
name: CreateNewScriptedConversation
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# CreateNewScriptedConversation

Creates a scripted conversation for the specified identifier and reports acceptance.

```lua
CreateNewScriptedConversation(conversation: integer): boolean
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.

## Returns

True if the request was accepted, otherwise false.

## Notes

Client only.

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, RestartScriptedConversation
