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
PauseScriptedConversation(conversation: Hash, pauseOption1: boolean = false, pauseOption2: boolean = false, pauseOption3: boolean = false, pauseOption4: boolean = false): void
```

## Parameters

- `conversation` (Hash): The conversation, by its name or its number in the game data.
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
