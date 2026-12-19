---
name: GetScriptedConversationState
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# GetScriptedConversationState

Returns the conversation state code. This code affects whether the current line is available.

```lua
GetScriptedConversationState(conversation: Hash): integer
```

## Parameters

- `conversation` (Hash): Conversation key to check.

## Returns

Signed 32-bit integer. Returns a signed property for a record looked up by identifier.

## Notes

Experimental client call.
