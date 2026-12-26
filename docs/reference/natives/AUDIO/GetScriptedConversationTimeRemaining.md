---
name: GetScriptedConversationTimeRemaining
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# GetScriptedConversationTimeRemaining

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
