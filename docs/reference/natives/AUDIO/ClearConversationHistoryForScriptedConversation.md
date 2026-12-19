---
name: ClearConversationHistoryForScriptedConversation
kind: native
category: AUDIO
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearConversationHistoryForScriptedConversation(0)
```
