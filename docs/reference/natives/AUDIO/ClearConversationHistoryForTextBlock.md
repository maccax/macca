---
name: ClearConversationHistoryForTextBlock
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# ClearConversationHistoryForTextBlock

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears the conversation history associated with a text block.

```lua
ClearConversationHistoryForTextBlock(blockHash: Hash): void
```

## Parameters

- `blockHash` (Hash): Hash of the localized text block.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- blockHash: hash of the localized text block
ClearConversationHistoryForTextBlock(blockHash)
```
