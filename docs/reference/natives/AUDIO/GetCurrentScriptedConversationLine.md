---
name: GetCurrentScriptedConversationLine
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# GetCurrentScriptedConversationLine

Returns the current line index in a scripted conversation, or −1 if no line is available.

```lua
GetCurrentScriptedConversationLine(conversation: integer): integer
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.

## Returns

Signed line index, or −1 when no line is available.

## Notes

Client only.

See also: IsScriptedConversationPlaying, StopScriptedConversation, CreateNewScriptedConversation, RestartScriptedConversation
