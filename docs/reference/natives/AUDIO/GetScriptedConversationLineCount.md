---
name: GetScriptedConversationLineCount
kind: native
category: AUDIO
status: stable
confidence: verified
---

# GetScriptedConversationLineCount

Returns the number of lines in a scripted conversation or minus one if it cannot be found.

```lua
GetScriptedConversationLineCount(conversation: Hash): integer
```

## Parameters

- `conversation` (Hash): Key of an existing scripted conversation.

## Returns

The scripted conversation's line count, or -1 if the conversation cannot be found.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptedConversationLineCount(conversation))
```
