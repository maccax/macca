---
name: IsScriptedConversionOngoing
kind: native
category: AUDIO
status: stable
confidence: strong
---

# IsScriptedConversionOngoing

Tells whether a conversation is paused and ready to start again.

```lua
IsScriptedConversionOngoing(conversation: integer): boolean
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.

## Returns

true when the conversation is paused and can start again, otherwise false; false while it plays.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsScriptedConversionOngoing(0))
```

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
