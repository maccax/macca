---
name: ClearConversationHistoryForScriptedConversation
kind: native
category: AUDIO
status: stable
confidence: strong
---

# ClearConversationHistoryForScriptedConversation

Lets a conversation say all its lines again.

```lua
ClearConversationHistoryForScriptedConversation(conversation: Hash): void
```

## Parameters

- `conversation` (Hash): The conversation, by its name or its number in the game data.

## Returns

No return value.

## Notes

Client only. Seen in game on 22/12/2026: a conversation of five lines says one each time; the sixth time it ends at once, silent. After this call, it speaks again.

## Example

```lua
ClearConversationHistoryForScriptedConversation(GetHashKey('AG_SUR_GEAR_COLLECTED2'))
```

See also: StartScriptConversation, ClearConversationHistory
