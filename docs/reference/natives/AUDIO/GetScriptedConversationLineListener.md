---
name: GetScriptedConversationLineListener
kind: native
category: AUDIO
status: stable
confidence: verified
---

# GetScriptedConversationLineListener

Returns the second ped associated with the line or a null handle if unavailable.

```lua
GetScriptedConversationLineListener(conversation: Hash, lineIndex: integer): Entity
```

## Parameters

- `conversation` (Hash): Key of the current conversation.
- `lineIndex` (integer): Zero-based line index.

## Returns

Returns the entity associated with a selected conversation entry. An unavailable entry yields a null reference.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptedConversationLineListener(conversation, 0))
```

See also: GetCurrentScriptedConversationLine, PauseScriptedConversation, PlayPedAmbientSpeechNative
