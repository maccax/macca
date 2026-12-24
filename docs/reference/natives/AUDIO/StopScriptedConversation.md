---
name: StopScriptedConversation
kind: native
category: AUDIO
status: stable
confidence: strong
---

# StopScriptedConversation

Stops a conversation.

```lua
StopScriptedConversation(conversation: Hash, finishLine: boolean = false, stopOption: boolean = false): integer
```

## Parameters

- `conversation` (Hash): Conversation identifier. Zero and removed conversations are not found.
- `finishLine` (boolean, false by default): false stops at once; true probably lets the current line finish.
- `stopOption` (boolean, false by default): true cuts at the next marker of the playback; when there is none, finishLine decides.

## Returns

The rank of the current line, 0 included; -1 when the conversation is not found.

## Notes

Client only. Seen in game on 19/12/2026.

## Example

```lua
-- this conversation stops at once
local function silence(conversation)
    if IsScriptedConversationPlaying(conversation) then StopScriptedConversation(conversation) end
end
```

See also: StartScriptConversation, IsScriptedConversationPlaying, GetCurrentScriptedConversationLine
