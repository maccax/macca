---
name: CreateScriptedConversationWithKey
kind: native
category: AUDIO
status: stable
confidence: verified
---

# CreateScriptedConversationWithKey

Creates a conversation with a second key and the default variant. An existing conversation is accepted if the current thread already owns it.

```lua
CreateScriptedConversationWithKey(conversationId: integer, key: integer): boolean
```

## Parameters

- `conversationId` (integer): Conversation identifier to create.
- `key` (integer): Explicit secondary creation key.

## Returns

Boolean result of the test.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CreateScriptedConversationWithKey(0, 0))
```
