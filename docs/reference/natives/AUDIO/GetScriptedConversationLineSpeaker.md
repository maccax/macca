---
name: GetScriptedConversationLineSpeaker
kind: native
category: AUDIO
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptedConversationLineSpeaker(conversation, 0))
```
