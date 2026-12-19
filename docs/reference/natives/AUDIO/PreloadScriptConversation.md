---
name: PreloadScriptConversation
kind: native
category: AUDIO
status: stable
confidence: strong
---

# PreloadScriptConversation

Loads a conversation so that it can start.

```lua
PreloadScriptConversation(conversation: Hash): integer
```

## Parameters

- `conversation` (Hash): The conversation, by its number in the game data.

## Returns

State of its loading; 2 when the conversation does not exist. Not a boolean.

## Notes

Client only. Seen in game on 18/12/2026. Create the conversation first, wait until it is loaded, then start it.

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

See also: CreateNewScriptedConversation, AddPedToConversation, IsScriptedConversationLoaded, StartScriptConversation, IsScriptedConversationPlaying, GetCurrentScriptedConversationLine
