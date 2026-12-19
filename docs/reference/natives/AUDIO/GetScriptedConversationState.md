---
name: GetScriptedConversationState
kind: native
category: AUDIO
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptedConversationState(conversation))
```
