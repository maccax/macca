---
name: HasScriptedConversationReachedEndThreshold
kind: native
category: AUDIO
status: stable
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

True if the conversation exists and has reached its end threshold.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasScriptedConversationReachedEndThreshold(conversation))
```
