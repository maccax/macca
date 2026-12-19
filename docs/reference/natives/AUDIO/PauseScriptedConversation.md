---
name: PauseScriptedConversation
kind: native
category: AUDIO
status: stable
confidence: verified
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

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
PauseScriptedConversation(0, true, true, true, true)
```

See also: IsScriptedConversationPlaying, StopScriptedConversation, GetCurrentScriptedConversationLine, CreateNewScriptedConversation
