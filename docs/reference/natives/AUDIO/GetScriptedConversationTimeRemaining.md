---
name: GetScriptedConversationTimeRemaining
kind: native
category: AUDIO
status: stable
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

The estimated time until the last line, or 0 if unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptedConversationTimeRemaining(conversation))
```
