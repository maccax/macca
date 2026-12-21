---
name: AddPedToConversation
kind: native
category: AUDIO
status: stable
confidence: strong
---

# AddPedToConversation

Gives a role of the conversation to a ped.

```lua
AddPedToConversation(conversation: Hash, ped: Ped, role: Hash): void
```

## Parameters

- `conversation` (Hash): The conversation, by its number in the game data.
- `ped` (Ped): The ped who speaks.
- `role` (Hash): Whose lines it says: a role of the conversation.

## Returns

No return value.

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

See also: CreateNewScriptedConversation, PreloadScriptConversation, IsScriptedConversationLoaded, StartScriptConversation, IsScriptedConversationPlaying, GetCurrentScriptedConversationLine
