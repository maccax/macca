---
name: SetEntityForNullConvPed
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SetEntityForNullConvPed

Lets a role of a conversation speak from an entity: a radio, a car.

```lua
SetEntityForNullConvPed(conversation: Hash, role: Hash, entity: Entity): void
```

## Parameters

- `conversation` (Hash): The conversation, by its name or its hash.
- `role` (Hash): Who speaks: a role of the conversation.
- `entity` (Entity): The vehicle, object or character the voice comes from.

## Returns

No direct return value.

## Notes

Client only. Seen in game on 22/12/2026: the voice is heard and the game shows its subtitle. Between PreloadScriptConversation and StartScriptConversation; the guide has the whole recipe.

## Example

```lua
SetEntityForNullConvPed(GetHashKey('AG_SUR_GEN_CHATTER_2E'), 0xFB54A1B0, PlayerPedId())
```

See also: SetPositionForNullConvPed, AddPedToConversation, CreateNewScriptedConversation, StartScriptConversation
