---
name: GetScriptedConversationTimeRemaining
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# GetScriptedConversationTimeRemaining

Estimates the time left to the last line. Returns zero when unavailable. Units are not confirmed yet.

```lua
GetScriptedConversationTimeRemaining(conversation: Hash): integer
```

## Parameters

- `conversation` (Hash): Hash of the created conversation.

## Returns

Estimates the time left to the last line. Returns zero when unavailable. Units are not confirmed yet.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- conversation: hash of the created conversation
print(GetScriptedConversationTimeRemaining(conversation))
```
