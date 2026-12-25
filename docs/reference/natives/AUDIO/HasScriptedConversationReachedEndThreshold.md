---
name: HasScriptedConversationReachedEndThreshold
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# HasScriptedConversationReachedEndThreshold

Checks whether the conversation has reached its end threshold. Returns false for a missing conversation.

```lua
HasScriptedConversationReachedEndThreshold(conversation: Hash): boolean
```

## Parameters

- `conversation` (Hash): Hash of the created conversation.

## Returns

Checks whether the conversation has reached its end threshold. Returns false for a missing conversation.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- conversation: hash of the created conversation
print(HasScriptedConversationReachedEndThreshold(conversation))
```
