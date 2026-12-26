---
name: GetScriptedConversationLineCount
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# GetScriptedConversationLineCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
