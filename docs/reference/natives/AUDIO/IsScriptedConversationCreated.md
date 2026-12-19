---
name: IsScriptedConversationCreated
kind: native
category: AUDIO
status: stable
confidence: strong
---

# IsScriptedConversationCreated

Tests whether the scripted conversation has been created.

```lua
IsScriptedConversationCreated(conversation: integer): boolean
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.

## Returns

True if the scripted conversation has been created, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsScriptedConversationCreated(0))
```

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
