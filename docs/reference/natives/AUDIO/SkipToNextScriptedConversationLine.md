---
name: SkipToNextScriptedConversationLine
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SkipToNextScriptedConversationLine

Advances the specified conversation to its next line.

```lua
SkipToNextScriptedConversationLine(conversation: integer): void
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SkipToNextScriptedConversationLine(0)
```

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
