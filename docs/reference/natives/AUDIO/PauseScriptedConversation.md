---
name: PauseScriptedConversation
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# PauseScriptedConversation

Pauses the specified scripted conversation using four playback switches.

```lua
PauseScriptedConversation(conversation: integer, pauseOption1: boolean, pauseOption2: boolean, pauseOption3: boolean, pauseOption4: boolean): void
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.
- `pauseOption1` (boolean): Independent pause switch at this position. Its playback effect remains unresolved. Observed examples include false.
- `pauseOption2` (boolean): Independent pause switch at this position. Its playback effect remains unresolved. Observed examples include true.
- `pauseOption3` (boolean): Independent pause switch at this position. Its playback effect remains unresolved. Observed examples include false.
- `pauseOption4` (boolean): Independent pause switch at this position. Its playback effect remains unresolved. Observed examples include true.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
