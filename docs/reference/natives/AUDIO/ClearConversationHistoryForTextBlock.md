---
name: ClearConversationHistoryForTextBlock
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# ClearConversationHistoryForTextBlock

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
