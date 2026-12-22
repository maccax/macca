---
name: GetCurrentScriptedConversationLine
kind: native
category: AUDIO
status: stable
confidence: verified
---

# GetCurrentScriptedConversationLine

Returns the line a conversation has reached.

```lua
GetCurrentScriptedConversationLine(conversation: Hash): integer
```

## Parameters

- `conversation` (Hash): The conversation, by its number in the game data.

## Returns

Number of the line being said, from 0; -1 when there is none.

## Notes

Client only. Seen in game on 18/12/2026: the two main characters talked.

## Example

```lua
-- Two peds talk: the conversation and the two roles are hashes of the game data.
local function talk(conversation, first, firstRole, second, secondRole)
    if not CreateNewScriptedConversation(conversation) then return false end
    PreloadScriptConversation(conversation)
    AddPedToConversation(conversation, first, firstRole)
    AddPedToConversation(conversation, second, secondRole)
    local limit = GetGameTimer() + 15000
    while not IsScriptedConversationLoaded(conversation) and GetGameTimer() < limit do Wait(50) end
    return StartScriptConversation(conversation) ~= 5
end
```

See also: CreateNewScriptedConversation, PreloadScriptConversation, AddPedToConversation, IsScriptedConversationLoaded, StartScriptConversation, IsScriptedConversationPlaying
