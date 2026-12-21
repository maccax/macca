---
name: CreateNewScriptedConversation
kind: native
category: AUDIO
status: stable
confidence: strong
---

# CreateNewScriptedConversation

Creates a conversation of the game, the first step before making peds say it.

```lua
CreateNewScriptedConversation(conversation: Hash): boolean
```

## Parameters

- `conversation` (Hash): The conversation, by its number in the game data.

## Returns

true when the conversation is created, false when it is refused (already there, or unknown).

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

See also: PreloadScriptConversation, AddPedToConversation, IsScriptedConversationLoaded, StartScriptConversation, IsScriptedConversationPlaying, GetCurrentScriptedConversationLine
