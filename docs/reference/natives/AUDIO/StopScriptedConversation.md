---
name: StopScriptedConversation
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# StopScriptedConversation

Requests a stop and returns the current line index, or -1 when the conversation is missing.

```lua
StopScriptedConversation(conversation: integer, finishLine: boolean, stopOption: boolean): integer
```

## Parameters

- `conversation` (integer): 32-bit identifier of the scripted conversation. Reuse the identifier used to create or look up that conversation.
- `finishLine` (boolean): Candidate switch for waiting until the current line ends. Timing requires confirmation. Observed examples include false, true.
- `stopOption` (boolean): Playback stop switch. Its individual effect is unresolved. Observed examples include false.

## Returns

Current line index at the stop request. A missing conversation gives -1.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: IsScriptedConversationPlaying, GetCurrentScriptedConversationLine, CreateNewScriptedConversation, RestartScriptedConversation
