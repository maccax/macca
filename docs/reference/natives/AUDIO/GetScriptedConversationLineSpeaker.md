---
name: GetScriptedConversationLineSpeaker
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# GetScriptedConversationLineSpeaker

Returns the ped who speaks the specified conversation line.

```lua
GetScriptedConversationLineSpeaker(conversation: Hash, lineIndex: integer): Entity
```

## Parameters

- `conversation` (Hash): Current conversation key.
- `lineIndex` (integer): Line index to resolve to a speaker.

## Returns

Entity reference.

## Notes

Experimental client call.
