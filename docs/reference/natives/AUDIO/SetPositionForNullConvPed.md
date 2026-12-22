---
name: SetPositionForNullConvPed
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SetPositionForNullConvPed

Lets a role of a conversation speak from a place, with no character.

```lua
SetPositionForNullConvPed(conversation: Hash, role: Hash, position: vector3): void
```

## Parameters

- `conversation` (Hash): The conversation, by its name or its hash.
- `role` (Hash): Who speaks: a role of the conversation.
- `position` (vector3): Where the voice comes from.

## Returns

No direct return value.

## Notes

Client only. Seen in game on 22/12/2026: the voice is heard and the game shows its subtitle. Between PreloadScriptConversation and StartScriptConversation; the guide has the whole recipe.

## Example

```lua
SetPositionForNullConvPed(GetHashKey('AG_SUR_GEN_CHATTER_2E'), 0xFB54A1B0, GetEntityCoords(PlayerPedId()))
```

See also: SetEntityForNullConvPed, AddPedToConversation, CreateNewScriptedConversation, StartScriptConversation
