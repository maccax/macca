---
name: StartScriptConversation
kind: native
category: AUDIO
status: stable
confidence: strong
---

# StartScriptConversation

Starts a loaded conversation.

```lua
StartScriptConversation(conversation: Hash): uint32
```

## Parameters

- `conversation` (Hash): The conversation, by its number in the game data.

## Returns

1 to 4: accepted. 5: the conversation does not exist or is busy.

## Notes

Client only. Seen in game on 18/12/2026: the two main characters talked. The value only says that the request was taken, not that someone speaks. EVENT_CONVERSATION_STATE_CHANGED follows its progress.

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

See also: CreateNewScriptedConversation, PreloadScriptConversation, AddPedToConversation, IsScriptedConversationLoaded, IsScriptedConversationPlaying, GetCurrentScriptedConversationLine
