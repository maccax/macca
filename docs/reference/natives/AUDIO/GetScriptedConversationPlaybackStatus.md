---
name: GetScriptedConversationPlaybackStatus
kind: native
category: AUDIO
status: stable
confidence: verified
---

# GetScriptedConversationPlaybackStatus

Returns a status derived from the conversation state and a record option. A missing conversation returns zero.

```lua
GetScriptedConversationPlaybackStatus(conversation: Hash): uint32
```

## Parameters

- `conversation` (Hash): Conversation key.

## Returns

Unsigned 32-bit result.

## Notes

Client only. The current result markers cannot retrieve this unsigned result. The example discards it. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptedConversationPlaybackStatus(conversation))
```
