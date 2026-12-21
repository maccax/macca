---
name: GetScriptedConversationLineCount
kind: native
category: AUDIO
status: experimental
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

Returns the number of lines in a scripted conversation or minus one if it cannot be found.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetScriptedConversationLineCount(conversation)
```
